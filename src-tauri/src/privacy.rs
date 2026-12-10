use super::{open, with_session, Result, Store, LIMIT};
use serde::Deserialize;
use std::{
    io::{Read, Write},
    process::{Command, Stdio},
};
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Mask {
    page: u32,
    rect: [f64; 4],
}

#[tauri::command]
pub async fn redact_copy(
    state: tauri::State<'_, Store>,
    id: u32,
    masks: Vec<Mask>,
) -> Result<Option<String>> {
    let Some(path) = super::page_copy::destination(false, "Redacted copy.pdf").await else {
        return Ok(None);
    };
    redact_to(state.inner().clone(), id, masks, path).await
}
pub(super) async fn redact_to(
    store: Store,
    id: u32,
    masks: Vec<Mask>,
    path: std::path::PathBuf,
) -> Result<Option<String>> {
    if masks.is_empty() || masks.len() > 1024 {
        return Err("Tandai minimal satu area, maksimal 1024".into());
    }
    if path
        .try_exists()
        .map_err(|_| "Tujuan tidak dapat diperiksa")?
    {
        return Err("Pilih nama baru".into());
    }
    let (runtime, dimensions, images) = with_session(store, id, move |s| {
        for m in &masks {
            let [l, t, r, b] = m.rect;
            if m.page >= s.pages
                || !m
                    .rect
                    .iter()
                    .all(|v| v.is_finite() && (0.0..=1.0).contains(v))
                || r <= l
                || b <= t
            {
                return Err("Area redaksi tidak valid".into());
            }
        }
        writeln!(s.input, "permit 0").map_err(|_| "Worker terputus")?;
        if s.line()? != "1" {
            return Err("Redaksi input terenkripsi/bertanda tangan/rusak ditolak".into());
        }
        let mut header = vec![];
        let mut images = vec![];
        let mut total = 0u64;
        for n in 0..s.pages {
            write!(s.input, "pixels {n}").map_err(|_| "Worker terputus")?;
            for m in masks.iter().filter(|m| m.page == n) {
                for x in m.rect {
                    write!(s.input, " {x}").map_err(|_| "Worker terputus")?;
                }
            }
            writeln!(s.input).map_err(|_| "Worker terputus")?;
            let dims: (u32, u32, f32, f32) =
                serde_json::from_str(&s.line()?).map_err(|_| "Dimensi raster tidak valid")?;
            if dims.0 == 0 || dims.1 == 0 || dims.0 > 16384 || dims.1 > 16384 {
                return Err("Ukuran raster tidak valid".into());
            }
            let len = 3 * u64::from(dims.0) * u64::from(dims.1);
            total += len;
            if total > LIMIT {
                std::io::copy(&mut s.out.by_ref().take(len), &mut std::io::sink())
                    .map_err(|_| "Raster terpotong")?;
                return Err("Total ekspor raster melampaui 128 MiB".into());
            }
            let mut rgb = vec![0; len as usize];
            s.out.read_exact(&mut rgb).map_err(|_| "Raster terpotong")?;
            images.push(rgb);
            header.push(dims)
        }
        Ok((s.runtime.clone(), header, images))
    })
    .await?;
    tauri::async_runtime::spawn_blocking(move || {
        let tmp = tempfile::NamedTempFile::new_in(path.parent().ok_or("Tujuan tidak valid")?)
            .map_err(|_| "File sementara gagal")?;
        let mut cmd =
            Command::new(runtime.join(format!("ig-pixels{}", std::env::consts::EXE_SUFFIX)));
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(0x08000000);
        }
        let mut child = cmd
            .stdin(Stdio::piped())
            .stdout(Stdio::from(tmp.reopen().map_err(|_| "Sink ekspor gagal")?))
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|_| "Writer raster tidak tersedia")?;
        let msg = serde_json::to_vec(&dimensions).map_err(|_| "Header raster gagal")?;
        let mut pipe = child.stdin.take().ok_or("Worker gagal")?;
        let sent = (|| -> std::io::Result<()> {
            pipe.write_all(&(msg.len() as u32).to_le_bytes())?;
            pipe.write_all(&msg)?;
            for im in images {
                pipe.write_all(&im)?
            }
            Ok(())
        })();
        drop(pipe);
        let result = child.wait_with_output().map_err(|_| "Writer gagal")?;
        if !result.status.success() {
            return Err("Validasi image-only gagal".into());
        }
        sent.map_err(|_| "Raster terpotong")?;
        tmp.as_file().sync_all().map_err(|_| "Flush gagal")?;
        let info = open(tmp.path().to_owned(), runtime, Store::default())?;
        if info.pages as usize != dimensions.len() {
            return Err("Halaman tidak lengkap".into());
        }
        tmp.persist_noclobber(&path)
            .map_err(|_| "Tujuan tidak ditimpa")?;
        Ok(Some(path.display().to_string()))
    })
    .await
    .map_err(|_| "Ekspor gagal")?
}
