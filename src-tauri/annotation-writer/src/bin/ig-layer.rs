use ig_annotation_writer::{
    ocr::{add_layer, Page},
    Result,
};
use std::io::{Read, Write};
fn work() -> Result<()> {
    let mut input = std::io::stdin().lock();
    let mut n = [0; 4];
    input.read_exact(&mut n)?;
    let len = u32::from_le_bytes(n) as usize;
    if len > 8 * 1024 * 1024 {
        return Err("Lapisan OCR terlalu besar".into());
    }
    let mut msg = vec![0; len];
    input.read_exact(&mut msg)?;
    let layers: Vec<Page> = serde_json::from_slice(&msg)?;
    let mut pdf = vec![];
    input.take(128 * 1024 * 1024 + 1).read_to_end(&mut pdf)?;
    if pdf.len() > 128 * 1024 * 1024 {
        return Err("Input terlalu besar".into());
    }
    let result = add_layer(&pdf, &layers)?;
    std::io::stdout().lock().write_all(&result)?;
    Ok(())
}
fn main() {
    if let Err(e) = work() {
        eprintln!("{e}");
        std::process::exit(1)
    }
}
