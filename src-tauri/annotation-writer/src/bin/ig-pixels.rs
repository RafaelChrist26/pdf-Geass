//! Redaction protocol: input is dimensions and final opaque RGB, not a PDF.
use std::io::Write;
fn main() {
    let r = ig_annotation_writer::rgb_pdf::build(std::io::stdin().lock(), false)
        .and_then(|b| Ok(std::io::stdout().lock().write_all(&b)?));
    if let Err(e) = r {
        eprintln!("{e}");
        std::process::exit(1)
    }
}
