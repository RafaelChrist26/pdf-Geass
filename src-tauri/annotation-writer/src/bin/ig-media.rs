//! PNG conversion is isolated from the UI and the PDFium process.
use ig_annotation_writer::{rgb_pdf, Result};
use std::io::{Cursor, Read, Write};
const LIMIT: usize = 128 << 20;
fn len(w: u32, h: u32) -> Result<usize> {
    if w == 0 || h == 0 || w > 16384 || h > 16384 || u64::from(w) * u64::from(h) > 24 * 1024 * 1024
    {
        return Err("Dimensi melebihi batas".into());
    }
    Ok(w as usize * h as usize)
}
fn decode(data: &[u8]) -> Result<(u32, u32, Vec<u8>)> {
    let mut r = png::Decoder::new_with_limits(Cursor::new(data), png::Limits { bytes: LIMIT })
        .read_info()?;
    let i = r.info();
    let (w, h) = (i.width, i.height);
    let pixels = len(w, h)?;
    if i.animation_control.is_some()
        || i.bit_depth != png::BitDepth::Eight
        || i.trns.is_some()
        || i.icc_profile.is_some()
    {
        return Err("PNG harus statis, 8-bit, tanpa profil ICC atau tRNS".into());
    }
    let ct = i.color_type;
    if !matches!(
        ct,
        png::ColorType::Rgb
            | png::ColorType::Rgba
            | png::ColorType::Grayscale
            | png::ColorType::GrayscaleAlpha
    ) {
        return Err("PNG palet tidak didukung".into());
    }
    let mut buf = vec![0; r.output_buffer_size().ok_or("Ukuran PNG")?];
    let o = r.next_frame(&mut buf)?;
    r.finish()?;
    let mut rgb = Vec::with_capacity(pixels * 3);
    for px in buf[..o.buffer_size()].chunks_exact(ct.samples()) {
        let (v, a) = match ct {
            png::ColorType::Rgb => ([px[0], px[1], px[2]], 255),
            png::ColorType::Rgba => ([px[0], px[1], px[2]], px[3]),
            png::ColorType::Grayscale => ([px[0]; 3], 255),
            _ => ([px[0]; 3], px[1]),
        };
        for c in v {
            rgb.push(((c as u32 * a as u32 + 255 * (255 - a as u32) + 127) / 255) as u8)
        }
    }
    Ok((w, h, rgb))
}
fn work() -> Result<Vec<u8>> {
    let op = std::env::args().nth(1).ok_or("Mode hilang")?;
    let mut b = vec![];
    std::io::stdin()
        .take((LIMIT + 1) as u64)
        .read_to_end(&mut b)?;
    if b.len() > LIMIT {
        return Err("Input terlalu besar".into());
    }
    match op.as_str() {
        "archive" => rgb_pdf::build(&b[..], true),
        "pdf" => {
            let (w, h, rgb) = decode(&b)?;
            let header = serde_json::to_vec(&[(w, h, w as f32 / 2., h as f32 / 2.)])?;
            rgb_pdf::build(
                Cursor::new((header.len() as u32).to_le_bytes())
                    .chain(Cursor::new(header))
                    .chain(Cursor::new(rgb)),
                false,
            )
        }
        "png" => {
            let mut r = &b[..];
            let mut n = [0; 4];
            r.read_exact(&mut n)?;
            let n = u32::from_le_bytes(n) as usize;
            if n > 2048 || n > r.len() {
                return Err("Header RGB".into());
            }
            let (hdr, rgb) = r.split_at(n);
            let [(w, h, _, _)]: [(u32, u32, f32, f32); 1] = serde_json::from_slice(hdr)?;
            if rgb.len() != len(w, h)? * 3 {
                return Err("RGB terpotong".into());
            }
            let mut out = vec![];
            {
                let mut enc = png::Encoder::new(&mut out, w, h);
                enc.set_color(png::ColorType::Rgb);
                enc.set_depth(png::BitDepth::Eight);
                let mut writer = enc.write_header()?;
                writer.write_image_data(rgb)?;
                writer.finish()?
            }
            if decode(&out)?.2 != rgb {
                return Err("Verifikasi PNG gagal".into());
            }
            Ok(out)
        }
        _ => Err("Mode media tidak dikenal".into()),
    }
}
fn main() {
    match work() {
        Ok(bytes) => {
            if std::io::stdout().lock().write_all(&bytes).is_err() {
                std::process::exit(1)
            }
        }
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(1)
        }
    }
}
