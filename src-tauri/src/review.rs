use super::{
    open,
    utilities::{inputs, page_text, permit},
    with_session, Result, Session, Store, LIMIT,
};
use regex::{Regex, RegexBuilder};
use std::{
    fs,
    io::Write,
    path::Path,
    process::{Command, Stdio},
    sync::LazyLock,
};
use tauri::Manager;

static PATTERNS: LazyLock<Vec<(&str, Regex)>> = LazyLock::new(|| {
    [
        ("NIK", r"\b[0-9]{16}\b"),
        ("email", r"(?i)\b[A-Z0-9._%+-]+@[A-Z0-9.-]+\.[A-Z]{2,}\b"),
        (
            "telepon",
            r"(?:\+62|\b0)[ -]?[0-9]{2,4}(?:[ -]?[0-9]{2,4}){2,3}\b",
        ),
        (
            "NPWP",
            r"\b(?:[0-9]{2}\.[0-9]{3}\.[0-9]{3}\.[0-9]-[0-9]{3}\.[0-9]{3}|[0-9]{15,16})\b",
        ),
        (
            "rekening",
            r"(?i)\b(?:rekening|rek\.?|account)\s*[:#-]?\s*[0-9]{6,20}\b",
        ),
    ]
    .map(|(n, p)| (n, Regex::new(p).expect("fixed expression")))
    .into()
});
pub(super) fn pattern_counts(s: &str) -> Vec<(&'static str, usize)> {
    PATTERNS
        .iter()
        .map(|(n, re)| (*n, re.find_iter(s).count()))
        .collect()
}
pub(super) fn expression(s: &str) -> Result<Regex> {
    if s.is_empty() || s.len() > 256 {
        return Err("Pola harus 1–256 byte".into());
    }
    let re = RegexBuilder::new(s)
        .size_limit(1 << 20)
        .dfa_size_limit(1 << 20)
        .build()
        .map_err(|_| "Pola tidak valid/terlalu kompleks")?;
    if re.is_match("") {
        return Err("Pola dapat cocok dengan teks kosong".into());
    }
    Ok(re)
}
fn walk_text(
    s: &mut Session,
    budget: &mut usize,
    mut page: impl FnMut(u32, &str) -> Result<()>,
) -> Result<()> {
    for p in 0..s.pages {
        let t = page_text(s, p)?;
        *budget = budget
            .checked_sub(t.len())
            .ok_or("Batas ekstraksi 16 MiB")?;
        page(p + 1, &t)?;
    }
    Ok(())
}
pub(super) fn worker_report(s: &Session, mode: &str) -> Result<Vec<u8>> {
    let mut cmd = Command::new(
        s.runtime
            .join(format!("ig-pages{}", std::env::consts::EXE_SUFFIX)),
    );
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000);
    }
    let mut child = cmd
        .arg(mode)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| "Worker inspeksi tidak tersedia")?;
    let sent = child
        .stdin
        .take()
        .ok_or("Input worker")?
        .write_all(&s.source);
    let out = child.wait_with_output().map_err(|_| "Inspeksi gagal")?;
    if !out.status.success() || sent.is_err() {
        return Err("Pemeriksaan struktur tidak lengkap".into());
    }
    Ok(out.stdout)
}
fn inventory(s: &Session) -> Result<String> {
    let bytes = worker_report(s, "--inspect")?;
    #[derive(serde::Deserialize)]
    struct Counts {
        info: bool,
        info_chars: usize,
        metadata_bytes: usize,
        attachment_bytes: usize,
        metadata_streams: usize,
        embedded_streams: usize,
        multiple_eof_markers: bool,
    }
    let c: Counts = serde_json::from_slice(&bytes).map_err(|_| "Laporan tidak valid")?;
    Ok(format!(
        "Info: {}; XMP/metadata streams: {}; embedded streams: {}; multiple EOF markers: {}; extracted Info chars: {}; metadata bytes: {}; attachment bytes: {}",
        c.info, c.metadata_streams, c.embedded_streams, c.multiple_eof_markers, c.info_chars, c.metadata_bytes, c.attachment_bytes
    ))
}
#[tauri::command]
pub async fn verify_redaction(app: tauri::AppHandle) -> Result<Option<String>> {
    let Some(paths) = inputs("pdf", false).await else {
        return Ok(None);
    };
    let file = paths
        .into_iter()
        .next()
        .ok_or("Pilih salinan yang sudah disimpan")?;
    let runtime = app
        .path()
        .resource_dir()
        .map_err(|_| "Lokasi runtime")?
        .join("runtime");
    tauri::async_runtime::spawn_blocking(move||{
        let store=Store::default();open(file,runtime,store.clone())?;
        let mut g=store.0.lock().map_err(|_|"Sesi gagal")?;let s=g.as_mut().ok_or("Sesi gagal")?;
        permit(s)?;let structure=inventory(s)?;
        let mut chars=0usize;let mut lines=Vec::new();let mut pages=0;
        walk_text(s,&mut (16<<20),|n,t|{chars+=t.chars().count();if !t.trim().is_empty(){pages+=1;}
            let counts=pattern_counts(t).into_iter().filter(|(_,v)|*v>0).map(|(k,v)|format!("{k}: {v}")).collect::<Vec<_>>();
            if !counts.is_empty(){if lines.len()>=512{return Err("Terlalu banyak halaman cocok; pemeriksaan tidak lengkap".into())} lines.push(format!("Page {n}: {}",counts.join(", ")))}
            Ok(())})?;
        Ok(Some(format!("{structure}\nNative text: {chars} chars · {pages} pages\nPattern preview: {}\nHeuristik, bukan jaminan aman. Periksa piksel dan revisi lama secara terpisah.",if lines.is_empty(){"—".into()}else{lines.join("\n")})))
    }).await.map_err(|_|"Inspeksi gagal")?
}
fn hits(s: &mut Session, re: &Regex, budget: &mut usize) -> Result<Vec<String>> {
    let mut rows = Vec::new();
    walk_text(s, budget, |n, t| {
        let count = re.find_iter(t).filter(|m| !m.is_empty()).count();
        if count > 0 {
            if rows.len() >= 512 {
                return Err("Batas halaman cocok".into());
            }
            rows.push(format!("{n} ({count})"))
        }
        Ok(())
    })?;
    Ok(rows)
}
#[tauri::command]
pub async fn search_native(
    app: tauri::AppHandle,
    state: tauri::State<'_, Store>,
    id: Option<u32>,
    pattern: String,
    folder: bool,
) -> Result<Option<String>> {
    let re = expression(&pattern)?;
    if !folder {
        return with_session(state.inner().clone(), id.ok_or("Buka PDF")?, move |s| {
            let r = hits(s, &re, &mut (16 << 20))?;
            Ok(Some(if r.is_empty() {
                "0 hits".into()
            } else {
                format!("Page (hits): {}", r.join(", "))
            }))
        })
        .await;
    }
    #[cfg(feature = "desktop-test")]
    let test_folder = std::env::var_os("IG_TEST_SEARCH_FOLDER").map(std::path::PathBuf::from);
    #[cfg(not(feature = "desktop-test"))]
    let test_folder: Option<std::path::PathBuf> = None;
    let dir = if let Some(p) = test_folder {
        p
    } else {
        let Some(f) = rfd::AsyncFileDialog::new()
            .set_title("Search top-level PDFs")
            .pick_folder()
            .await
        else {
            return Ok(None);
        };
        f.path().to_owned()
    };
    let runtime = app
        .path()
        .resource_dir()
        .map_err(|_| "Lokasi runtime")?
        .join("runtime");
    tauri::async_runtime::spawn_blocking(move || {
        let mut paths = Vec::new();
        let mut bytes = 0;
        let mut budget = 16 << 20;
        for (i, entry) in fs::read_dir(dir)
            .map_err(|_| "Folder tidak dapat dibuka")?
            .enumerate()
        {
            if i >= 4096 {
                return Err("Batas 4096 entri folder".into());
            }
            let entry = entry.map_err(|_| "Entri tidak terbaca")?;
            let p = entry.path();
            if !entry
                .file_type()
                .map_err(|_| "Tipe tidak tersedia")?
                .is_file()
                || !p.extension().is_some_and(|v| v.eq_ignore_ascii_case("pdf"))
            {
                continue;
            }
            paths.push(p);
            if paths.len() > 32 {
                return Err("Batas 32 PDF".into());
            }
        }
        paths.sort();
        let mut lines = vec![];
        for path in paths {
            let name = Path::new(&path)
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned();
            let store = Store::default();
            let result = open(path, runtime.clone(), store.clone());
            if result.is_err() {
                lines.push(format!("{name}: unreadable"));
                continue;
            }
            let mut g = store.0.lock().map_err(|_| "Sesi gagal")?;
            let s = g.as_mut().ok_or("Sesi hilang")?;
            bytes += s.source.len() as u64;
            if bytes > LIMIT {
                return Err("Batas input folder 128 MiB".into());
            }
            let r = hits(s, &re, &mut budget)?;
            lines.push(format!(
                "{name}: {}",
                if r.is_empty() {
                    "0 hits".into()
                } else {
                    r.join(", ")
                }
            ));
        }
        Ok(Some(if lines.is_empty() {
            "No PDF files".into()
        } else {
            lines.join("\n")
        }))
    })
    .await
    .map_err(|_| "Pencarian gagal")?
}
