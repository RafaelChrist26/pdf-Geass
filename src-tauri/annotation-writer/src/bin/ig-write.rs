use ig_annotation_writer::{
    marks::{batch, verify, Mark},
    Result,
};
use std::io::{Read, Write};
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Request {
    base_len: Option<usize>,
    mode: String,
    marks: Vec<Mark>,
}
fn work() -> Result<()> {
    let mut stdin = std::io::stdin().lock();
    let mut len = [0; 4];
    stdin.read_exact(&mut len)?;
    let n = u32::from_le_bytes(len) as usize;
    if n > 8 * 1024 * 1024 {
        return Err("Perubahan terlalu besar".into());
    }
    let mut json = vec![0; n];
    stdin.read_exact(&mut json)?;
    let request: Request = serde_json::from_slice(&json)?;
    let mut input = vec![];
    stdin.take(192 * 1024 * 1024 + 1).read_to_end(&mut input)?;
    if input.len() > 192 * 1024 * 1024 {
        return Err("Dokumen terlalu besar".into());
    }
    match request.mode.as_str() {
        "append" => {
            let bytes = batch(&input, &request.marks)?;
            std::io::stdout().lock().write_all(&bytes)?
        }
        "verify" => verify(
            &input,
            request.base_len.ok_or("Ukuran prefix diperlukan")?,
            &request.marks,
        )?,
        _ => return Err("Perintah writer tidak dikenal".into()),
    }
    Ok(())
}
fn main() {
    if let Err(e) = work() {
        eprintln!("{e}");
        std::process::exit(1)
    }
}
