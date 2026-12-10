use super::{with_session, Result, Store, LIMIT};
use ig_annotation_writer::pages::Request;
use serde::Deserialize;
use std::{
    fs,
    io::{Read, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::Arc,
};
use tempfile::NamedTempFile;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Edit {
    op: String,
    entry: Option<ig_annotation_writer::navigation::Entry>,
    pages: Vec<u32>,
    degrees: Option<i64>,
    rect: Option<[f32; 4]>,
    form: Option<ig_annotation_writer::forms::FieldEdit>,
    password: Option<String>,
    content: Option<ig_annotation_writer::content::Edit>,
}

impl Edit {
    pub(super) fn compression() -> Self {
        Self {
            op: "compress".into(),
            entry: None,
            pages: vec![],
            degrees: None,
            rect: None,
            form: None,
            password: None,
            content: None,
        }
    }
}
pub(super) fn candidate(
    runtime: &Path,
    inputs: &[Arc<Vec<u8>>],
    edit: &Edit,
    dir: &Path,
) -> Result<NamedTempFile> {
    let request = Request {
        op: edit.op.clone(),
        entry: edit.entry.clone(),
        pages: edit.pages.clone(),
        degrees: edit.degrees,
        rect: edit.rect,
        form: edit.form.clone(),
        password: edit.password.clone(),
        content: edit.content.clone(),
        sizes: inputs.iter().map(|v| v.len()).collect(),
    };
    let msg = serde_json::to_vec(&request).map_err(|_| "Permintaan gagal")?;
    let tmp = NamedTempFile::new_in(dir).map_err(|_| "Tidak dapat membuat file sementara")?;
    let mut cmd = Command::new(runtime.join(format!("ig-pages{}", std::env::consts::EXE_SUFFIX)));
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000);
    }
    let mut child = cmd
        .stdin(Stdio::piped())
        .stdout(Stdio::from(tmp.reopen().map_err(|_| "Sink gagal")?))
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|_| "Worker halaman tidak tersedia")?;
    let mut pipe = child.stdin.take().ok_or("Worker terputus")?;
    let sent = (|| -> std::io::Result<()> {
        pipe.write_all(&(msg.len() as u32).to_le_bytes())?;
        pipe.write_all(&msg)?;
        for v in inputs {
            pipe.write_all(v)?
        }
        Ok(())
    })();
    drop(pipe);
    let status = child.wait_with_output().map_err(|_| "Worker gagal")?;
    if !status.status.success() {
        return Err(format!(
            "Operasi ditolak: {}",
            String::from_utf8_lossy(&status.stderr).trim()
        ));
    }
    sent.map_err(|_| "Snapshot tidak terkirim")?;
    tmp.as_file().sync_all().map_err(|_| "Flush gagal")?;
    // Reopen the actual on-disk candidate through PDFium, not in the active session.
    super::open_with_password(
        tmp.path().to_owned(),
        runtime.to_owned(),
        Store::default(),
        edit.password.as_deref(),
    )?;
    Ok(tmp)
}

pub(super) async fn destination(split: bool, name: &str) -> Option<PathBuf> {
    #[cfg(feature = "desktop-test")]
    if let Some(p) = std::env::var_os("IG_TEST_DEST") {
        return Some(PathBuf::from(p));
    }
    let dlg = rfd::AsyncFileDialog::new();
    if split {
        dlg.set_title("Choose parent folder for split PDFs")
            .pick_folder()
            .await
    } else {
        dlg.add_filter("PDF", &["pdf"])
            .set_file_name(name)
            .save_file()
            .await
    }
    .map(|f| f.path().into())
}

#[tauri::command]
pub async fn page_copy(
    state: tauri::State<'_, Store>,
    id: u32,
    edit: Edit,
) -> Result<Option<String>> {
    if edit.pages.len() > 10000 {
        return Err("Seleksi terlalu besar".into());
    }
    let (source, runtime, count) = with_session(state.inner().clone(), id, |s| {
        writeln!(s.input, "permit 0").map_err(|_| "Worker terputus")?;
        if s.line()? != "1" {
            return Err("Sumber tidak dapat diubah".into());
        }
        Ok((s.source.clone(), s.runtime.clone(), s.pages))
    })
    .await?;
    let merge = edit.op == "merge";
    let extra_type = match edit.op.as_str() {
        "image-replace" => Some("pdf"),
        "import-csv" => Some("csv"),
        "import-fdf" => Some("fdf"),
        _ => None,
    };
    let split = edit.op == "split";
    #[cfg(feature = "desktop-test")]
    let extra = std::env::var_os("IG_TEST_EXTRA").map(PathBuf::from);
    #[cfg(not(feature = "desktop-test"))]
    let extra: Option<PathBuf> = None;
    let paths = if let Some(p) = extra.filter(|_| merge || extra_type.is_some()) {
        vec![p]
    } else if let Some(ext) = extra_type {
        match rfd::AsyncFileDialog::new()
            .add_filter(ext, &[ext])
            .set_title("Choose replacement image PDF or form data")
            .pick_file()
            .await
        {
            Some(f) => vec![f.path().to_owned()],
            None => return Ok(None),
        }
    } else if merge {
        match rfd::AsyncFileDialog::new()
            .add_filter("PDF", &["pdf"])
            .set_title("Append PDFs after active document")
            .pick_files()
            .await
        {
            Some(v) => v.into_iter().map(|f| f.path().to_owned()).collect(),
            None => return Ok(None),
        }
    } else {
        Vec::new()
    };
    if paths.len() > 15 {
        return Err("Maksimal 16 dokumen".into());
    }
    let Some(target) = destination(
        split,
        match edit.op.as_str() {
            "compress" => "Compressed copy.pdf",
            "encrypt" => "Encrypted copy.pdf",
            "sanitize" => "Sanitized copy.pdf",
            _ => "Page copy.pdf",
        },
    )
    .await
    else {
        return Ok(None);
    };
    publish_edit(source, runtime, count, edit, paths, target).await
}
pub(super) async fn publish_edit(
    source: Arc<Vec<u8>>,
    runtime: PathBuf,
    count: u32,
    edit: Edit,
    paths: Vec<PathBuf>,
    target: PathBuf,
) -> Result<Option<String>> {
    let split = edit.op == "split";
    tauri::async_runtime::spawn_blocking(move || {
        let mut total = source.len() as u64;
        let mut inputs = vec![source];
        for p in paths {
            let mut bytes = Vec::new();
            fs::File::open(p)
                .map_err(|_| "Input tidak dapat dibuka")?
                .take(LIMIT - total + 1)
                .read_to_end(&mut bytes)
                .map_err(|_| "Input gagal dibaca")?;
            total += bytes.len() as u64;
            if total > LIMIT {
                return Err("Total input melampaui 128 MiB".into());
            }
            inputs.push(Arc::new(bytes))
        }
        if split {
            let &[cut] = edit.pages.as_slice() else {
                return Err("Pilih satu nomor halaman pemisah".into());
            };
            if cut == 0 || cut >= count {
                return Err("Kedua bagian harus memiliki halaman".into());
            }
            let part = |pages: Vec<u32>| {
                candidate(
                    &runtime,
                    &inputs,
                    &Edit {
                        op: "extract".into(),
                        entry: None,
                        pages,
                        form: None,
                        password: None,
                        content: None,
                        degrees: None,
                        rect: None,
                    },
                    &target,
                )
            };
            let a = part((1..=cut).collect())?;
            let b = part((cut + 1..=count).collect())?;
            let stamp = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_err(|_| "Jam sistem tidak valid")?
                .as_nanos();
            let folder = target.join(format!("Split-{stamp}"));
            fs::create_dir(&folder).map_err(|_| "Folder baru tidak tersedia")?;
            let first = folder.join("Part-1.pdf");
            a.persist_noclobber(&first)
                .map_err(|_| format!("Bagian pertama tidak terbit: {}", folder.display()))?;
            b.persist_noclobber(folder.join("Part-2.pdf"))
                .map_err(|_| format!("Hanya bagian pertama terbit: {}", first.display()))?;
            Ok(Some(folder.display().to_string()))
        } else {
            if target.try_exists().map_err(|_| "Gagal memeriksa tujuan")? {
                return Err("Pilih nama baru; file tujuan sudah ada".into());
            }
            let tmp = candidate(
                &runtime,
                &inputs,
                &edit,
                target.parent().ok_or("Lokasi tujuan tidak valid")?,
            )?;
            tmp.persist_noclobber(&target)
                .map_err(|_| "Tujuan tidak ditimpa; simpan gagal")?;
            Ok(Some(target.display().to_string()))
        }
    })
    .await
    .map_err(|_| "Operasi halaman gagal")?
}
