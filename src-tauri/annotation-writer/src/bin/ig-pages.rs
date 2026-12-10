use ig_annotation_writer::{
    pages::{load, transform, Request},
    Result,
};
use std::io::{Read, Write};

fn work() -> Result<()> {
    let mut stdin = std::io::stdin().lock();
    let mode = std::env::args().nth(1);
    if matches!(
        mode.as_deref(),
        Some("--fields-csv" | "--fields-fdf" | "--accessibility")
    ) {
        let mut bytes = vec![];
        stdin.take((128 << 20) + 1).read_to_end(&mut bytes)?;
        if bytes.len() > 128 << 20 {
            return Err("Document limit".into());
        }
        if mode.as_deref() == Some("--accessibility") {
            serde_json::to_writer(
                std::io::stdout().lock(),
                &ig_annotation_writer::accessibility::report(&load(&bytes)?)?,
            )?;
            return Ok(());
        }
        let data = ig_annotation_writer::exchange::export(
            &load(&bytes)?,
            mode.as_ref().unwrap().trim_start_matches("--fields-"),
        )?;
        return Ok(std::io::stdout().lock().write_all(&data)?);
    }
    if matches!(mode.as_deref(), Some("--inspect" | "--comments")) {
        let mut data = Vec::new();
        stdin.take((128 << 20) + 1).read_to_end(&mut data)?;
        if data.len() > 128 << 20 {
            return Err("Batas 128 MiB".into());
        }
        if mode.as_deref() == Some("--inspect") {
            serde_json::to_writer(
                std::io::stdout().lock(),
                &ig_annotation_writer::inspect::inventory(&data)?,
            )?;
        } else {
            serde_json::to_writer(
                std::io::stdout().lock(),
                &ig_annotation_writer::review_edit::comments(&data)?,
            )?;
        }
        return Ok(());
    }
    let mut size = [0u8; 4];
    stdin.read_exact(&mut size)?;
    let size = u32::from_le_bytes(size) as usize;
    if size > 256 * 1024 {
        return Err("Permintaan terlalu besar".into());
    }
    let mut header = vec![0; size];
    stdin.read_exact(&mut header)?;
    let request: Request = serde_json::from_slice(&header)?;
    if request.sizes.is_empty() || request.sizes.len() > 16 {
        return Err("Jumlah dokumen tidak valid".into());
    }
    let mut total = 0usize;
    let mut docs = vec![];
    for &len in &request.sizes {
        total = total.checked_add(len).ok_or("Ukuran tidak valid")?;
        if total > 128 * 1024 * 1024 {
            return Err("Input melampaui 128 MiB".into());
        }
        let mut bytes = vec![0; len];
        stdin.read_exact(&mut bytes)?;
        if matches!(request.op.as_str(), "import-csv" | "import-fdf") && docs.len() == 1 {
            if request.sizes.len() != 2 {
                return Err("Expected PDF and field data".into());
            }
            let data = ig_annotation_writer::exchange::import(
                docs.pop().unwrap(),
                bytes,
                request.op.trim_start_matches("import-"),
            )?;
            return Ok(std::io::stdout().lock().write_all(&data)?);
        }
        docs.push(load(&bytes)?)
    }
    let out = transform(&request, docs)?;
    std::io::stdout().lock().write_all(&out)?;
    Ok(())
}
fn main() {
    if let Err(e) = work() {
        eprintln!("{e}");
        std::process::exit(1)
    }
}
