use super::{with_session, Result, Session, Store};
use std::io::Read;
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
    serde_json::from_slice(&super::review::worker_report(s, "--accessibility")?)
        .map_err(|_| "Invalid report".into())
}
#[tauri::command]
pub async fn pdf_accessibility(
    state: tauri::State<'_, Store>,
    id: u32,
) -> Result<serde_json::Value> {
    with_session(state.inner().clone(), id, |s| access(s)).await
}
