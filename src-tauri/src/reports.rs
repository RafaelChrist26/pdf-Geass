use super::{with_session, Result, Session, Store};
use std::{
    io::{Read, Write},
    process::{Command, Stdio},
};
use tauri::Manager;
#[tauri::command]
pub async fn offline_notices(app: tauri::AppHandle) -> Result<String> {
    let p = app
        .path()
        .resource_dir()
        .map_err(|_| "Runtime missing")?
        .join("runtime/notices/offline.json");
    let mut s = String::new();
    std::fs::File::open(p)
        .map_err(|_| "Offline notices unavailable")?
        .take((32 << 20) + 1)
        .read_to_string(&mut s)
        .map_err(|_| "Invalid notice file")?;
    if s.len() > 32 << 20 {
        return Err("Notice limit".into());
    }
    Ok(s)
}
pub(super) fn access(s: &Session) -> Result<serde_json::Value> {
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
        .arg("--accessibility")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| "Worker missing")?;
    let sent = child
        .stdin
        .take()
        .ok_or("Worker unavailable")?
        .write_all(&s.source);
    let o = child.wait_with_output().map_err(|_| "Worker failed")?;
    if !o.status.success() || sent.is_err() {
        return Err("Incomplete accessibility check".into());
    }
    serde_json::from_slice(&o.stdout).map_err(|_| "Invalid report".into())
}
#[tauri::command]
pub async fn pdf_accessibility(
    state: tauri::State<'_, Store>,
    id: u32,
) -> Result<serde_json::Value> {
    with_session(state.inner().clone(), id, |s| access(s)).await
}
