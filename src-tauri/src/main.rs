mod cli;
mod reports;
use reports::{offline_notices, pdf_accessibility};
mod ocr_copy;
mod page_copy;
mod privacy;
mod review;
use review::{search_native, verify_redaction};
#[cfg(test)]
mod review_tests;
use ocr_copy::ocr_copy;
mod save;
mod utilities;
use page_copy::page_copy;
use privacy::redact_copy;
use save::{page_geometry, save_copy, selection};
use std::{
    fs::File,
    io::{BufRead, BufReader, Read, Write},
    path::PathBuf,
    process::{Child, ChildStdin, ChildStdout, Command, Stdio},
    sync::{Arc, Mutex},
};
use tauri::{Manager, State};
use utilities::utility;

type Result<T> = std::result::Result<T, String>;
const LIMIT: u64 = 128 * 1024 * 1024;
#[derive(Default, Clone)]
struct Store(Arc<Mutex<Option<Session>>>);
struct Session {
    pages: u32,
    source: Arc<Vec<u8>>,
    runtime: PathBuf,
    id: u32,
    child: Child,
    input: ChildStdin,
    out: BufReader<ChildStdout>,
}
impl Drop for Session {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
impl Session {
    fn line(&mut self) -> Result<String> {
        let mut s = String::new();
        self.out
            .by_ref()
            .take(4 * 1024 * 1024)
            .read_line(&mut s)
            .map_err(|_| "Worker terputus")?;
        if !s.ends_with('\n') || s.trim() == "ERR" {
            return Err("Worker tidak dapat memproses PDF".into());
        }
        Ok(s.trim_end().to_owned())
    }
}
#[derive(serde::Serialize)]
struct Document {
    id: u32,
    pages: u32,
    name: String,
    ocr: bool,
}
fn open(path: PathBuf, runtime: PathBuf, store: Store) -> Result<Document> {
    open_with_password(path, runtime, store, None)
}
fn open_with_password(
    path: PathBuf,
    runtime: PathBuf,
    store: Store,
    password: Option<&str>,
) -> Result<Document> {
    if password.is_some_and(|p| p.is_empty() || p.len() > 127 || p.contains('\0')) {
        return Err("Password tidak valid".into());
    }
    let file = File::open(&path).map_err(|_| "File tidak dapat dibaca")?;
    let mut data = Vec::new();
    file.take(LIMIT + 1)
        .read_to_end(&mut data)
        .map_err(|_| "Gagal membaca file")?;
    if data.len() as u64 > LIMIT {
        return Err("Batas M1 adalah 128 MiB".into());
    }
    let mut cmd = Command::new(runtime.join(format!("ig-worker{}", std::env::consts::EXE_SUFFIX)));
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000);
    }
    if password.is_some() {
        cmd.arg("--password-stdin");
    }
    let mut child = cmd
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|_| "Worker PDFium tidak tersedia")?;
    let data = Arc::new(data);
    let mut session = Session {
        pages: 0,
        source: data.clone(),
        runtime,
        id: child.id(),
        input: child.stdin.take().unwrap(),
        out: BufReader::new(child.stdout.take().unwrap()),
        child,
    };
    if let Some(pw) = password {
        writeln!(session.input, "{}", pw.len())
            .and_then(|_| session.input.write_all(pw.as_bytes()))
            .map_err(|_| "Worker terputus")?;
    }
    writeln!(session.input, "{}", data.len())
        .and_then(|_| session.input.write_all(&data))
        .map_err(|_| "Gagal mengirim PDF")?;
    let pages = session
        .line()
        .and_then(|s| {
            s.parse::<u32>()
                .map_err(|_| "Jumlah halaman tidak valid".into())
        })
        .map_err(|_| "Tidak dapat membuka PDF (rusak, terkunci, atau tidak didukung)")?;
    session.pages = pages;
    let info = Document {
        ocr: cfg!(any(target_os = "linux", windows)),
        id: session.id,
        pages,
        name: path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned(),
    };
    *store.0.lock().map_err(|_| "Sesi gagal")? = Some(session);
    Ok(info)
}
#[tauri::command]
async fn open_pdf(
    app: tauri::AppHandle,
    state: State<'_, Store>,
    password: Option<String>,
) -> Result<Option<Document>> {
    #[cfg(feature = "desktop-test")]
    let fixture = {
        // Test-only: with IG_TEST_REOPEN the second Open returns the saved copy (IG_TEST_DEST).
        static OPENED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
        let again = OPENED.swap(true, std::sync::atomic::Ordering::SeqCst);
        let var = if again && std::env::var_os("IG_TEST_REOPEN").is_some() {
            "IG_TEST_DEST"
        } else {
            "IG_TEST_FIXTURE"
        };
        std::env::var_os(var).map(PathBuf::from)
    };
    #[cfg(not(feature = "desktop-test"))]
    let fixture: Option<PathBuf> = None;
    let path = if let Some(p) = fixture {
        p
    } else {
        match rfd::AsyncFileDialog::new()
            .add_filter("PDF", &["pdf"])
            .pick_file()
            .await
        {
            None => return Ok(None),
            Some(f) => f.path().into(),
        }
    };
    let runtime = app
        .path()
        .resource_dir()
        .map_err(|_| "Lokasi runtime tidak ditemukan")?
        .join("runtime");
    let store = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        open_with_password(path, runtime, store, password.as_deref())
    })
    .await
    .map_err(|_| "Worker gagal")?
    .map(Some)
}
async fn with_session<T: Send + 'static>(
    store: Store,
    id: u32,
    f: impl FnOnce(&mut Session) -> Result<T> + Send + 'static,
) -> Result<T> {
    tauri::async_runtime::spawn_blocking(move || {
        let mut guard = store.0.lock().map_err(|_| "Sesi gagal")?;
        let s = guard
            .as_mut()
            .filter(|s| s.id == id)
            .ok_or("Sesi kedaluwarsa")?;
        f(s)
    })
    .await
    .map_err(|_| "Worker gagal")?
}
#[tauri::command]
async fn page_size(state: State<'_, Store>, id: u32, page: u32) -> Result<[f64; 2]> {
    with_session(state.inner().clone(), id, move |s| {
        writeln!(s.input, "size {page}").map_err(|_| "Worker terputus")?;
        serde_json::from_str(&s.line()?).map_err(|_| "Ukuran tidak valid".into())
    })
    .await
}
#[tauri::command]
async fn tile(
    state: State<'_, Store>,
    id: u32,
    page: u32,
    rect: [u32; 6],
) -> Result<tauri::ipc::Response> {
    let [fw, fh, x, y, w, h] = rect;
    if w == 0 || h == 0 || w > 1024 || h > 1024 {
        return Err("Tile terlalu besar".into());
    }
    with_session(state.inner().clone(), id, move |s| {
        writeln!(s.input, "tile {page} {fw} {fh} {x} {y} {w} {h}")
            .map_err(|_| "Worker terputus")?;
        let len = s.line()?.parse::<usize>().map_err(|_| "Tile gagal")?;
        if len != (w * h * 4) as usize {
            return Err("Ukuran tile salah".into());
        }
        let mut bytes = vec![0; len];
        s.out
            .read_exact(&mut bytes)
            .map_err(|_| "Data tile terpotong")?;
        Ok(tauri::ipc::Response::new(bytes))
    })
    .await
}
#[tauri::command]
async fn find_text(
    state: State<'_, Store>,
    id: u32,
    page: u32,
    query: String,
) -> Result<Vec<Vec<[f64; 4]>>> {
    if query.is_empty() || query.encode_utf16().count() > 256 || query.contains('\0') {
        return Err("Kueri tidak valid".into());
    }
    let units = query
        .encode_utf16()
        .map(|u| u.to_string())
        .collect::<Vec<_>>()
        .join(" ");
    with_session(state.inner().clone(), id, move |s| {
        writeln!(s.input, "find {page} {units}").map_err(|_| "Worker terputus")?;
        serde_json::from_str(&s.line()?).map_err(|_| "Hasil pencarian tidak valid".into())
    })
    .await
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn copy_reopens_written_revision_and_rejects_existing_destination() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let source = std::fs::read(root.join("../.cache/m1 fixture.pdf")).unwrap();
        let marks = vec![ig_annotation_writer::marks::Mark {
            page: 1,
            id: "m2-test".into(),
            kind: "Square".into(),
            points: vec![[20., 30.], [80., 120.]],
            text: "".into(),
        }];
        let dir = tempfile::tempdir().unwrap();
        let target = dir.path().join("new.pdf");
        save::copy(&root.join("runtime"), &source, &marks, &target).unwrap();
        let first = std::fs::read(&target).unwrap();
        assert!(first.starts_with(&source));
        assert!(first.len() > source.len());
        assert!(save::copy(&root.join("runtime"), &source, &marks, &target).is_err());
        assert_eq!(std::fs::read(&target).unwrap(), first);
        let original = dir.path().join("source.pdf");
        std::fs::write(&original, &source).unwrap();
        let alias = dir.path().join("alias.pdf");
        std::fs::hard_link(&original, &alias).unwrap();
        assert!(save::copy(&root.join("runtime"), &source, &marks, &alias).is_err());
        assert_eq!(std::fs::read(&original).unwrap(), source);
        assert_eq!(std::fs::read(&alias).unwrap(), source);
    }
    #[test]
    fn failed_replace_preserves_active_snapshot_then_success_reaps_worker() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let source = root.join("../.cache/m1 fixture.pdf");
        let runtime = root.join("runtime");
        let store = Store::default();
        let first = open(source.clone(), runtime.clone(), store.clone()).unwrap();
        assert_eq!(first.pages, 3);
        assert!(open(root.join("Cargo.toml"), runtime.clone(), store.clone()).is_err());
        assert_eq!(store.0.lock().unwrap().as_ref().unwrap().id, first.id);
        let second = open(source, runtime, store.clone()).unwrap();
        assert_ne!(first.id, second.id);
        #[cfg(target_os = "linux")]
        assert!(!PathBuf::from(format!("/proc/{}", first.id)).exists());
    }
}
#[cfg(feature = "desktop-test")]
#[tauri::command]
fn test_report(app: tauri::AppHandle, result: serde_json::Value) -> Result<()> {
    let path = std::env::var_os("IG_TEST_REPORT").ok_or("No test output")?;
    std::fs::write(path, result.to_string()).map_err(|_| "Test output failed")?;
    app.exit(0);
    Ok(())
}
fn main() {
    if std::env::args_os().len() > 1 {
        std::process::exit(cli::run());
    }
    let builder = tauri::Builder::default().manage(Store::default());
    #[cfg(feature = "desktop-test")]
    let builder = builder
        .on_page_load(|web, payload| {
            if std::env::var_os("IG_TEST_REPORT").is_some()
                && payload.event() == tauri::webview::PageLoadEvent::Finished
            {
                let bench = std::env::var("IG_BENCH").as_deref() == Ok("1");
                // Only compiled in the test binary. Read the checkout's harness,
                // not a user-supplied path or document script.
                let harness = std::fs::read_to_string(concat!(
                    env!("CARGO_MANIFEST_DIR"),
                    "/../tests/desktop.js"
                ))
                .expect("desktop test harness");
                let pages=match std::env::var("IG_TEST_PAGES").as_deref(){Ok("split")=>"'split'",Ok("merge")=>"'merge'",Ok("compress")=>"'compress'",Ok("reorder")=>"'reorder'",_=>"false"};
                let forms=std::env::var("IG_TEST_FORMS").as_deref()==Ok("1");
                let ocr=serde_json::to_string(&std::env::var("IG_TEST_OCR").unwrap_or_default()).unwrap();
                let utility=serde_json::to_string(&std::env::var("IG_TEST_UTILITY").unwrap_or_default()).unwrap();
                let redact=std::env::var("IG_TEST_REDACT").as_deref()==Ok("1");
                let _ = web.eval(format!(
                    "window.IG_UTILITY={utility};window.IG_OCR={ocr};window.IG_REDACT={redact};window.IG_FORMS={forms};window.IG_PAGES={pages};window.IG_BENCH={bench};{harness}"
                ));
            }
        })
        .invoke_handler(tauri::generate_handler![
            open_pdf,
            page_size,
            tile,
            find_text,
            utility,
            offline_notices,
            pdf_accessibility,
            verify_redaction, search_native,
            test_report,
            ocr_copy,
            redact_copy,
            page_copy,
            save_copy,
            page_geometry,
            selection
        ]);
    #[cfg(not(feature = "desktop-test"))]
    let builder = builder.invoke_handler(tauri::generate_handler![
        verify_redaction,
        search_native,
        utility,
        offline_notices,
        pdf_accessibility,
        open_pdf,
        ocr_copy,
        redact_copy,
        page_copy,
        page_size,
        tile,
        find_text,
        save_copy,
        page_geometry,
        selection
    ]);
    builder
        .run(tauri::generate_context!())
        .expect("desktop runtime");
}
