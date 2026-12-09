use super::{with_session, Result, Store};
use ig_annotation_writer::marks::Mark;
use std::{
    io::{Read, Write},
    path::Path,
    process::{Command, Stdio},
};

fn writer(
    runtime: &Path,
    mode: &str,
    pdf: &[u8],
    base_len: usize,
    marks: &[Mark],
    output: Stdio,
) -> Result<()> {
    let msg =
        serde_json::to_vec(&serde_json::json!({"mode":mode,"marks":marks,"base_len":base_len}))
            .map_err(|_| "Data tidak valid")?;
    if msg.len() > 8 * 1024 * 1024 {
        return Err("Perubahan terlalu besar".into());
    }
    let mut cmd = Command::new(runtime.join(format!("ig-write{}", std::env::consts::EXE_SUFFIX)));
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000);
    }
    let mut child = cmd
        .stdin(Stdio::piped())
        .stdout(output)
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|_| "Writer tidak tersedia")?;
    let mut input = child.stdin.take().ok_or("Writer terputus")?;
    let sent = input
        .write_all(&(msg.len() as u32).to_le_bytes())
        .and_then(|_| input.write_all(&msg))
        .and_then(|_| input.write_all(pdf));
    drop(input);
    let run = child.wait_with_output().map_err(|_| "Writer gagal")?;
    if !run.status.success() {
        return Err(format!(
            "Revisi ditolak: {}",
            String::from_utf8_lossy(&run.stderr).trim()
        ));
    }
    sent.map_err(|_| "Gagal mengirim snapshot".into())
}

pub(super) fn copy(runtime: &Path, source: &[u8], marks: &[Mark], target: &Path) -> Result<()> {
    if target
        .try_exists()
        .map_err(|_| "Tidak dapat memeriksa tujuan")?
    {
        return Err("Pilih nama baru; file tujuan sudah ada".into());
    }
    let tmp = tempfile::NamedTempFile::new_in(target.parent().ok_or("Tujuan tidak valid")?)
        .map_err(|_| "Gagal membuat salinan sementara")?;
    writer(
        runtime,
        "append",
        source,
        source.len(),
        marks,
        Stdio::from(tmp.reopen().map_err(|_| "Gagal membuka sink")?),
    )?;
    tmp.as_file()
        .sync_all()
        .map_err(|_| "Gagal flush; salinan tidak diterbitkan")?;
    let mut bytes = vec![];
    tmp.reopen()
        .map_err(|_| "Gagal membuka ulang kandidat")?
        .take(192 * 1024 * 1024 + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| "Kandidat tidak terbaca")?;
    if bytes.len() > 192 * 1024 * 1024 || bytes.len() <= source.len() || !bytes.starts_with(source)
    {
        return Err("Prefix tidak identik; salinan ditolak".into());
    }
    writer(
        runtime,
        "verify",
        &bytes,
        source.len(),
        marks,
        Stdio::null(),
    )?;
    tmp.persist_noclobber(target)
        .map_err(|_| "Tujuan berubah atau tidak dapat ditulis; file lama tidak ditimpa")?;
    Ok(())
}
#[tauri::command]
pub async fn save_copy(state: tauri::State<'_, Store>, id: u32, marks: Vec<Mark>) -> Result<bool> {
    if marks.is_empty() || marks.len() > 2048 {
        return Err("Jumlah perubahan tidak valid".into());
    }
    let (source, runtime) = with_session(state.inner().clone(), id, |s| {
        writeln!(s.input, "permit 0").map_err(|_| "Worker terputus")?;
        if s.line()? != "1" {
            return Err("PDF terenkripsi, bertanda tangan, atau perlu repair".into());
        }
        Ok((s.source.clone(), s.runtime.clone()))
    })
    .await?;
    #[cfg(feature = "desktop-test")]
    let fixed = std::env::var_os("IG_TEST_DEST").map(std::path::PathBuf::from);
    #[cfg(not(feature = "desktop-test"))]
    let fixed: Option<std::path::PathBuf> = None;
    let target = if let Some(path) = fixed {
        path
    } else {
        match rfd::AsyncFileDialog::new()
            .add_filter("PDF", &["pdf"])
            .set_file_name("Annotated copy.pdf")
            .save_file()
            .await
        {
            Some(f) => f.path().to_owned(),
            None => return Ok(false),
        }
    };
    tauri::async_runtime::spawn_blocking(move || copy(&runtime, &source, &marks, &target))
        .await
        .map_err(|_| "Writer gagal")??;
    Ok(true)
}
#[tauri::command]
pub async fn page_geometry(
    state: tauri::State<'_, Store>,
    id: u32,
    page: u32,
) -> Result<[[f64; 2]; 3]> {
    with_session(state.inner().clone(), id, move |s| {
        writeln!(s.input, "geometry {page}").map_err(|_| "Worker terputus")?;
        serde_json::from_str(&s.line()?).map_err(|_| "Geometri halaman tidak valid".into())
    })
    .await
}
#[tauri::command]
pub async fn selection(
    state: tauri::State<'_, Store>,
    id: u32,
    page: u32,
    ends: [f64; 4],
) -> Result<Vec<[f64; 4]>> {
    with_session(state.inner().clone(), id, move |s| {
        let [x, y, u, v] = ends;
        writeln!(s.input, "select {page} {x} {y} {u} {v}").map_err(|_| "Worker terputus")?;
        serde_json::from_str(&s.line()?).map_err(|_| "Seleksi tidak valid".into())
    })
    .await
}
