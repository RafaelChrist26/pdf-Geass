use super::{open, page_copy, with_session, Result, Session, Store, LIMIT};
use std::{
    fs::File,
    io::{Read, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
};
use tauri::Manager;
use tempfile::NamedTempFile;

pub(super) async fn inputs(ext: &str, multi: bool) -> Option<Vec<PathBuf>> {
    #[cfg(feature = "desktop-test")]
    if let Ok(s) = std::env::var("IG_TEST_INPUTS") {
        return serde_json::from_str(&s).ok();
    }
    let dlg = rfd::AsyncFileDialog::new().add_filter(ext, &[ext]);
    if multi {
        dlg.pick_files()
            .await
            .map(|v| v.into_iter().map(|f| f.path().into()).collect())
    } else {
        dlg.pick_file().await.map(|f| vec![f.path().into()])
    }
}
async fn dest(name: &str, folder: bool) -> Option<PathBuf> {
    #[cfg(feature = "desktop-test")]
    if let Some(p) = std::env::var_os("IG_TEST_DEST") {
        return Some(p.into());
    }
    let d = rfd::AsyncFileDialog::new();
    (if folder {
        d.set_title("Choose batch output folder")
            .pick_folder()
            .await
    } else {
        d.add_filter(name.rsplit('.').next()?, &[name.rsplit('.').next()?])
            .set_file_name(name)
            .save_file()
            .await
    })
    .map(|f| f.path().into())
}
pub(super) fn permit(s: &mut Session) -> Result<()> {
    writeln!(s.input, "permit 0").map_err(|_| "Worker terputus")?;
    if s.line()? != "1" {
        return Err("PDF rusak, terenkripsi atau bertanda tangan ditolak".into());
    }
    Ok(())
}
type Dimensions = (u32, u32, f32, f32);
fn pixels(s: &mut Session, page: u32) -> Result<(Dimensions, Vec<u8>)> {
    if page >= s.pages {
        return Err("Halaman tidak tersedia".into());
    }
    writeln!(s.input, "pixels {page}").map_err(|_| "Worker terputus")?;
    let dims: Dimensions = serde_json::from_str(&s.line()?).map_err(|_| "Geometri tidak valid")?;
    let n = u64::from(dims.0) * u64::from(dims.1);
    if n == 0 || n > 24 * 1024 * 1024 {
        return Err("Raster terlalu besar".into());
    }
    let mut b = vec![0; (n * 3) as usize];
    s.out.read_exact(&mut b).map_err(|_| "Raster terpotong")?;
    Ok((dims, b))
}
pub(super) fn page_text(s: &mut Session, page: u32) -> Result<String> {
    writeln!(s.input, "text {page}").map_err(|_| "Worker terputus")?;
    let n = s
        .line()?
        .parse::<usize>()
        .map_err(|_| "Frame teks tidak valid")?;
    if n % 2 != 0 || n > 4 * 1024 * 1024 {
        return Err("Frame teks terlalu besar".into());
    }
    let mut bytes = vec![0; n];
    s.out.read_exact(&mut bytes).map_err(|_| "Teks terpotong")?;
    let word = String::from_utf16(
        &bytes
            .chunks_exact(2)
            .map(|v| u16::from_le_bytes([v[0], v[1]]))
            .collect::<Vec<_>>(),
    )
    .map_err(|_| "UTF-16 tidak valid")?;
    Ok(word)
}
fn text(s: &mut Session) -> Result<Vec<u8>> {
    let mut all = String::new();
    let mut any = false;
    for page in 0..s.pages {
        let word = page_text(s, page)?;
        any |= !word.trim().is_empty();
        if page > 0 {
            all.push_str("\n\x0c\n")
        }
        all.push_str(&word);
        if all.len() > 16 << 20 {
            return Err("Batas teks 16 MiB".into());
        }
    }
    if !any {
        return Err("Tidak ada teks asli; teks scan memerlukan OCR".into());
    }
    Ok(all.into_bytes())
}
fn temp(target: &Path) -> Result<NamedTempFile> {
    if target
        .try_exists()
        .map_err(|_| "Tujuan tidak dapat diperiksa")?
    {
        return Err("Pilih nama baru".into());
    }
    NamedTempFile::new_in(target.parent().ok_or("Lokasi tujuan")?)
        .map_err(|_| "File sementara gagal".into())
}
fn publish(tmp: NamedTempFile, target: &Path) -> Result<String> {
    tmp.as_file().sync_all().map_err(|_| "Flush gagal")?;
    tmp.persist_noclobber(target)
        .map_err(|_| "Tujuan tidak ditimpa")?;
    Ok(target.display().to_string())
}
fn media(
    runtime: &Path,
    target: &Path,
    op: &str,
    parts: Vec<Vec<u8>>,
    pages: u32,
) -> Result<String> {
    let tmp = temp(target)?;
    let fields = matches!(op, "--fields-csv" | "--fields-fdf");
    let name = if fields { "ig-pages" } else { "ig-media" };
    let mut cmd = Command::new(runtime.join(format!("{name}{}", std::env::consts::EXE_SUFFIX)));
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000);
    }
    let mut c = cmd
        .arg(op)
        .stdin(Stdio::piped())
        .stdout(Stdio::from(tmp.reopen().map_err(|_| "Sink gagal")?))
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| "Worker media tidak tersedia")?;
    let mut pipe = c.stdin.take().ok_or("Worker terputus")?;
    let sent = parts.iter().try_for_each(|x| pipe.write_all(x));
    drop(pipe);
    if !c.wait().map_err(|_| "Worker media gagal")?.success() || sent.is_err() {
        return Err("Format, dimensi atau data tidak didukung; tidak ada file diterbitkan".into());
    }
    if !fields
        && op != "png"
        && open(tmp.path().into(), runtime.into(), Store::default())?.pages != pages
    {
        return Err("Jumlah halaman hasil salah".into());
    }
    publish(tmp, target)
}
fn batch_one(src: PathBuf, dir: &Path, runtime: &Path, sanitize: bool) -> Result<String> {
    let store = Store::default();
    open(src.clone(), runtime.into(), store.clone())?;
    let mut g = store.0.lock().map_err(|_| "Sesi batch")?;
    let s = g.as_mut().ok_or("Sesi batch hilang")?;
    permit(s)?;
    let mut name = src.file_stem().ok_or("Nama input")?.to_os_string();
    name.push(if sanitize {
        ".sanitized.pdf"
    } else {
        ".compressed.pdf"
    });
    let target = dir.join(name);
    if target.try_exists().map_err(|_| "Tujuan gagal")? {
        return Err(format!("Sudah ada: {}", target.display()));
    }
    let tmp = page_copy::candidate(
        runtime,
        &[s.source.clone()],
        &if sanitize {
            serde_json::from_value(serde_json::json!({"op":"sanitize","pages":[]}))
                .map_err(|_| "Invalid recipe")?
        } else {
            page_copy::Edit::compression()
        },
        dir,
    )?;
    publish(tmp, &target)
}
#[tauri::command]
pub async fn utility(
    app: tauri::AppHandle,
    state: tauri::State<'_, Store>,
    id: Option<u32>,
    op: String,
    page: u32,
) -> Result<Option<String>> {
    let runtime = app
        .path()
        .resource_dir()
        .map_err(|_| "Lokasi runtime")?
        .join("runtime");
    if matches!(op.as_str(), "import" | "batch" | "batch-sanitize") {
        let batch = op != "import";
        let Some(paths) = inputs(if batch { "pdf" } else { "png" }, batch).await else {
            return Ok(None);
        };
        if paths.is_empty() || paths.len() > 16 || (!batch && paths.len() != 1) {
            return Err("Pilih 1–16 PDF atau satu PNG".into());
        }
        let Some(target) = dest("Image.pdf", batch).await else {
            return Ok(None);
        };
        return tauri::async_runtime::spawn_blocking(move || {
            if batch {
                let mut lines = vec![];
                for p in paths {
                    let source = p.display().to_string();
                    lines.push(
                        match batch_one(p, &target, &runtime, op == "batch-sanitize") {
                            Ok(to) => format!("{source}: OK — {to}"),
                            Err(e) => format!("{source}: Gagal — {e}"),
                        },
                    )
                }
                return Ok(Some(lines.join("\n")));
            }
            let mut b = vec![];
            File::open(&paths[0])
                .map_err(|_| "PNG tidak dapat dibuka")?
                .take(LIMIT + 1)
                .read_to_end(&mut b)
                .map_err(|_| "PNG gagal dibaca")?;
            if b.len() as u64 > LIMIT {
                return Err("Batas PNG 128 MiB".into());
            }
            media(&runtime, &target, "pdf", vec![b], 1).map(Some)
        })
        .await
        .map_err(|_| "Operasi media gagal")?;
    }
    let id = id.ok_or("Buka dokumen")?;
    if op == "compare" || op == "compareText" {
        let Some(paths) = inputs("pdf", false).await else {
            return Ok(None);
        };
        let path = paths.into_iter().next().ok_or("Pilih pembanding")?;
        return with_session(state.inner().clone(), id, move |s| {
            permit(s)?;
            let other = Store::default();
            open(path, runtime, other.clone())?;
            let mut g = other.0.lock().map_err(|_| "Sesi pembanding")?;
            let b = g.as_mut().ok_or("Sesi pembanding")?;
            permit(b)?;
            let mut changed = vec![];
            let mut total = 0u64;
            for p in 0..s.pages.max(b.pages) {
                if p >= s.pages.min(b.pages) {
                    changed.push(p + 1);
                    continue;
                }
                if op == "compareText" {
                    let a = page_text(s, p)?;
                    let c = page_text(b, p)?;
                    total += (a.len() + c.len()) as u64;
                    if total > 16 << 20 {
                        return Err("Batas compare teks 16 MiB".into());
                    }
                    if a != c {
                        changed.push(p + 1)
                    }
                    continue;
                }
                let a = pixels(s, p)?;
                let c = pixels(b, p)?;
                total += (a.1.len() + c.1.len()) as u64;
                if total > 2 * LIMIT {
                    return Err("Batas compare 256 MiB raster".into());
                }
                if a != c {
                    changed.push(p + 1)
                }
            }
            let mode = if op == "compareText" {
                "teks asli"
            } else {
                "144 dpi"
            };
            Ok(Some(if changed.is_empty() {
                if op == "compareText" {
                    "Identik pada teks asli".into()
                } else {
                    "Identik pada raster 144 dpi".into()
                }
            } else {
                format!(
                    "Halaman berbeda ({mode}): {}",
                    changed
                        .iter()
                        .map(u32::to_string)
                        .collect::<Vec<_>>()
                        .join(", ")
                )
            }))
        })
        .await;
    }
    let name = match op.as_str() {
        "fields-csv" => "Fields.csv",
        "fields-fdf" => "Fields.fdf",
        "png" => "Page.png",
        "text" => "Text.txt",
        "comments" => "Comments.json",
        "archive" => "Archive.pdf",
        _ => return Err("Operasi tidak dikenal".into()),
    };
    let Some(target) = dest(name, false).await else {
        return Ok(None);
    };
    with_session(state.inner().clone(), id, move |s| {
        permit(s)?;
        if op == "text" || op == "comments" {
            let data = if op == "text" {
                text(s)?
            } else {
                super::review::worker_report(s, "--comments")?
            };
            let mut t = temp(&target)?;
            t.write_all(&data).map_err(|_| "Gagal menulis teks")?;
            return publish(t, &target).map(Some);
        }
        if matches!(op.as_str(), "fields-csv" | "fields-fdf") {
            return media(
                &runtime,
                &target,
                &format!("--{op}"),
                vec![s.source.to_vec()],
                0,
            )
            .map(Some);
        }
        let mut dims = vec![];
        let mut parts = vec![];
        let mut total = 0usize;
        let pages = if op == "png" {
            page..page.checked_add(1).ok_or("Halaman salah")?
        } else {
            0..s.pages
        };
        for p in pages {
            let (d, rgb) = pixels(s, p)?;
            total += rgb.len();
            if total + 512 * 1024 > LIMIT as usize {
                return Err("Batas ekspor 128 MiB".into());
            }
            dims.push(d);
            parts.push(rgb)
        }
        let hdr = serde_json::to_vec(&dims).map_err(|_| "Frame gagal")?;
        parts.insert(0, hdr);
        parts.insert(0, (parts[0].len() as u32).to_le_bytes().to_vec());
        media(&runtime, &target, &op, parts, dims.len() as u32).map(Some)
    })
    .await
}
