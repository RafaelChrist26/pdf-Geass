use super::{open, with_session, Result, Store, LIMIT};
use ig_annotation_writer::ocr::{Page, Word};
use std::{
    io::{Read, Write},
    path::Path,
    process::{Command, Stdio},
};

fn worker(dir: &Path, name: &str) -> Command {
    let mut cmd = Command::new(dir.join(format!("{name}{}", std::env::consts::EXE_SUFFIX)));
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000);
    }
    cmd.current_dir(dir);
    cmd
}

fn recognize(runtime: &Path, lang: &str, w: u32, h: u32, rgb: &[u8]) -> Result<Vec<Word>> {
    let mut proc = worker(&runtime.join("ocr"), "ig-ocr")
        .arg(lang)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| "Worker OCR terverifikasi tidak tersedia")?;
    let mut stdin = proc.stdin.take().ok_or("Worker OCR terputus")?;
    let sent = writeln!(stdin, "{w} {h}").and_then(|_| stdin.write_all(rgb));
    drop(stdin);
    let result = proc.wait_with_output().map_err(|_| "OCR gagal")?;
    if cfg!(windows) && result.status.code() == Some(3) {
        // The recognizer for this language is not installed in Windows. Never fall back to another language.
        return Err(format!(
            "Pengenal OCR Windows untuk bahasa ini belum terpasang. Pasang lewat Pengaturan > Waktu & bahasa > Bahasa & wilayah > tambah bahasa ({}), lalu mulai ulang aplikasi. Atau, sebagai administrator: Add-WindowsCapability -Online -Name Language.OCR~~~{}~0.0.1.0",
            if lang == "ind" { "Indonesia" } else { "English" },
            if lang == "ind" { "id-ID" } else { "en-US" }
        ).into());
    }
    if !result.status.success() || sent.is_err() {
        return Err("Model tidak tersedia atau halaman gagal dikenali".into());
    }
    let data = std::str::from_utf8(&result.stdout).map_err(|_| "Encoding hasil OCR tidak valid")?;
    let mut words = vec![];
    for line in data.lines() {
        let mut f = line.splitn(5, '\t');
        let mut r = [0.; 4];
        for i in 0..4 {
            let n = f
                .next()
                .and_then(|s| s.parse::<u32>().ok())
                .ok_or("Koordinat OCR tidak valid")?;
            r[i] = n as f64 / if i % 2 == 0 { w } else { h } as f64;
        }
        let text = f.next().ok_or("Kata OCR hilang")?.to_owned();
        if words.len() >= 32768 {
            return Err("Terlalu banyak kata OCR".into());
        }
        words.push(Word { rect: r, text })
    }
    Ok(words)
}

#[tauri::command]
pub async fn ocr_copy(
    state: tauri::State<'_, Store>,
    id: u32,
    lang: String,
) -> Result<Option<String>> {
    if !cfg!(any(target_os = "linux", windows)) {
        return Err("OCR tidak tersedia di platform ini".into());
    }
    let Some(path) = super::page_copy::destination(false, "Searchable copy.pdf").await else {
        return Ok(None);
    };
    ocr_to(state.inner().clone(), id, lang, path).await
}
pub(super) async fn ocr_to(
    store: Store,
    id: u32,
    lang: String,
    path: std::path::PathBuf,
) -> Result<Option<String>> {
    if !cfg!(any(target_os = "linux", windows)) {
        return Err("OCR tidak tersedia di platform ini".into());
    }
    if lang != "eng" && lang != "ind" {
        return Err("Pilih bahasa Inggris atau Indonesia".into());
    }
    if path
        .try_exists()
        .map_err(|_| "Tujuan tidak dapat diperiksa")?
    {
        return Err("Pilih nama baru".into());
    }
    let (source, runtime, layers) = with_session(store, id, move |s| {
        writeln!(s.input, "permit 0").map_err(|_| "Worker terputus")?;
        if s.line()? != "1" {
            return Err("OCR dokumen rusak, terenkripsi atau bertanda tangan ditolak".into());
        }
        let mut layers = vec![];
        let mut total = 0u64;
        let mut word_count = 0;
        for page in 0..s.pages {
            writeln!(s.input, "geometry {page}").map_err(|_| "Worker terputus")?;
            let axes = serde_json::from_str(&s.line()?).map_err(|_| "Geometri halaman gagal")?;
            writeln!(s.input, "hastext {page}").map_err(|_| "Worker terputus")?;
            if s.line()? == "1" {
                layers.push(Page {
                    axes,
                    words: vec![],
                });
                continue;
            }
            writeln!(s.input, "pixels {page}").map_err(|_| "Worker terputus")?;
            let (w, h, _, _): (u32, u32, f32, f32) =
                serde_json::from_str(&s.line()?).map_err(|_| "Raster OCR tidak valid")?;
            if w == 0 || h == 0 || w > 16384 || h > 16384 {
                return Err("Ukuran raster tidak valid".into());
            }
            let len = 3 * u64::from(w) * u64::from(h);
            total += len;
            if total > LIMIT {
                std::io::copy(&mut s.out.by_ref().take(len), &mut std::io::sink())
                    .map_err(|_| "Raster terpotong")?;
                return Err("Batas OCR 128 MiB RGB per dokumen".into());
            }
            let mut rgb = vec![0; len as usize];
            s.out.read_exact(&mut rgb).map_err(|_| "Raster terpotong")?;
            let words = recognize(&s.runtime, &lang, w, h, &rgb)?;
            word_count += words.len();
            if word_count > 65536 {
                return Err("Lapisan teks terlalu besar".into());
            }
            layers.push(Page { axes, words })
        }
        if word_count == 0 {
            return Err("Tidak ada teks baru. Halaman yang sudah berisi teks dilewati.".into());
        }
        Ok((s.source.clone(), s.runtime.clone(), layers))
    })
    .await?;
    tauri::async_runtime::spawn_blocking(move || {
        let msg = serde_json::to_vec(&layers).map_err(|_| "Tidak dapat menyusun lapisan")?;
        if msg.len() > 8 * 1024 * 1024 {
            return Err("Lapisan OCR terlalu besar".into());
        }
        let tmp = tempfile::NamedTempFile::new_in(path.parent().ok_or("Tujuan tidak valid")?)
            .map_err(|_| "File sementara gagal")?;
        let mut child = worker(&runtime, "ig-layer")
            .stdin(Stdio::piped())
            .stdout(Stdio::from(tmp.reopen().map_err(|_| "Sink gagal")?))
            .stderr(Stdio::null())
            .spawn()
            .map_err(|_| "Writer OCR tidak tersedia")?;
        let mut input = child.stdin.take().ok_or("Writer terputus")?;
        let sent = input
            .write_all(&(msg.len() as u32).to_le_bytes())
            .and_then(|_| input.write_all(&msg))
            .and_then(|_| input.write_all(&source));
        drop(input);
        if !child.wait().map_err(|_| "Writer gagal")?.success() || sent.is_err() {
            return Err("Tidak dapat memasang lapisan teks yang lengkap".into());
        }
        tmp.as_file().sync_all().map_err(|_| "Flush gagal")?;
        if open(tmp.path().to_owned(), runtime, Store::default())?.pages as usize != layers.len() {
            return Err("Reopen kandidat OCR gagal".into());
        }
        tmp.persist_noclobber(&path)
            .map_err(|_| "Tujuan tidak ditimpa")?;
        Ok(Some(path.display().to_string()))
    })
    .await
    .map_err(|_| "OCR gagal")?
}
