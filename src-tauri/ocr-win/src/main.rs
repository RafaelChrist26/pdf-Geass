//! Windows built-in OCR worker (Windows.Media.Ocr). Local only: no network, no cloud, no model download.
//!
//! Same contract as the Linux `ig-ocr` worker so the caller is shared:
//!   args:   `eng` | `ind`
//!   stdin:  "W H\n" followed by W*H*3 RGB bytes
//!   stdout: one line per word, "x0\ty0\tx1\ty1\ttext", pixel coordinates in the original image
//! Extra modes:
//!   `langs`                 list recognizer language tags installed for this Windows user
//!   `diag <png> <phrase>`   JSON evidence: package identity, languages, words with boxes
#[cfg(not(windows))]
fn main() {
    eprintln!("ig-ocr-win works on Windows only");
    std::process::exit(2)
}

#[cfg(windows)]
fn main() {
    win::run()
}

#[cfg(windows)]
mod win {
    use std::io::{Read, Write};
    use windows::{
        core::HSTRING,
        Globalization::Language,
        Graphics::Imaging::{BitmapPixelFormat, SoftwareBitmap},
        Media::Ocr::OcrEngine,
        Storage::Streams::{DataWriter, InMemoryRandomAccessStream},
        Win32::{
            Foundation::{ERROR_INSUFFICIENT_BUFFER, WIN32_ERROR},
            Storage::Packaging::Appx::GetCurrentPackageFullName,
            System::WinRT::{RoInitialize, RO_INIT_MULTITHREADED},
        },
    };

    struct Word {
        text: String,
        x0: u32,
        y0: u32,
        x1: u32,
        y1: u32,
    }

    pub fn run() {
        // Ignore "already initialised with another mode"; the call is only needed once per thread.
        let _ = unsafe { RoInitialize(RO_INIT_MULTITHREADED) };
        let args: Vec<String> = std::env::args().skip(1).collect();
        let code = match args.first().map(String::as_str) {
            Some("langs") => languages().map(|l| println!("{}", l.join("\n"))).map(|_| 0),
            Some("diag") if args.len() == 3 => diag(&args[1], &args[2]).map(|_| 0),
            Some(lang) if args.len() == 1 => stream(lang).map(|_| 0),
            _ => Err("usage: ig-ocr-win <eng|ind> | langs | diag <png> <phrase>".into()),
        };
        match code {
            Ok(c) => std::process::exit(c),
            Err(e) => {
                eprintln!("{e}");
                // 3 = requested recognizer language is not installed (callers show install help).
                std::process::exit(if e.starts_with("LANGUAGE_UNAVAILABLE") { 3 } else { 1 })
            }
        }
    }

    fn languages() -> Result<Vec<String>, String> {
        let list = OcrEngine::AvailableRecognizerLanguages().map_err(|e| e.to_string())?;
        let mut tags = vec![];
        for l in list {
            tags.push(l.LanguageTag().map_err(|e| e.to_string())?.to_string());
        }
        Ok(tags)
    }

    fn prefix(lang: &str) -> Option<&'static str> {
        match lang {
            "eng" => Some("en"),
            "ind" => Some("id"),
            _ => None,
        }
    }

    fn engine(lang: &str) -> Result<(OcrEngine, String), String> {
        let want = prefix(lang).ok_or("language must be eng or ind")?;
        let list = OcrEngine::AvailableRecognizerLanguages().map_err(|e| e.to_string())?;
        for l in list {
            let tag = l.LanguageTag().map_err(|e| e.to_string())?.to_string();
            let low = tag.to_ascii_lowercase();
            if low == want || low.starts_with(&format!("{want}-")) {
                let lang: Language = Language::CreateLanguage(&HSTRING::from(tag.as_str()))
                    .map_err(|e| e.to_string())?;
                let e = OcrEngine::TryCreateFromLanguage(&lang).map_err(|e| e.to_string())?;
                return Ok((e, tag));
            }
        }
        Err(format!("LANGUAGE_UNAVAILABLE {want}"))
    }

    /// RGB rows -> recognized words in the coordinates of the original image.
    fn recognize(
        engine: &OcrEngine,
        w: u32,
        h: u32,
        rgb: &[u8],
    ) -> Result<(String, Vec<Word>), String> {
        if w == 0 || h == 0 || rgb.len() != 3 * w as usize * h as usize {
            return Err("invalid raster".into());
        }
        let max = OcrEngine::MaxImageDimension().map_err(|e| e.to_string())?.max(1);
        // The engine refuses larger images; shrink by nearest neighbour and map boxes back.
        let (sw, sh) = if w.max(h) > max {
            let k = max as f64 / w.max(h) as f64;
            (((w as f64 * k) as u32).max(1), ((h as f64 * k) as u32).max(1))
        } else {
            (w, h)
        };
        let mut bgra = Vec::with_capacity(4 * sw as usize * sh as usize);
        for y in 0..sh {
            let sy = (u64::from(y) * u64::from(h) / u64::from(sh)) as usize;
            for x in 0..sw {
                let sx = (u64::from(x) * u64::from(w) / u64::from(sw)) as usize;
                let i = 3 * (sy * w as usize + sx);
                bgra.extend_from_slice(&[rgb[i + 2], rgb[i + 1], rgb[i], 255]);
            }
        }
        let stream = InMemoryRandomAccessStream::new().map_err(|e| e.to_string())?;
        let writer = DataWriter::CreateDataWriter(&stream).map_err(|e| e.to_string())?;
        writer.WriteBytes(&bgra).map_err(|e| e.to_string())?;
        let buffer = writer.DetachBuffer().map_err(|e| e.to_string())?;
        let bitmap = SoftwareBitmap::CreateCopyFromBuffer(
            &buffer,
            BitmapPixelFormat::Bgra8,
            sw as i32,
            sh as i32,
        )
        .map_err(|e| e.to_string())?;
        let result = engine
            .RecognizeAsync(&bitmap)
            .map_err(|e| e.to_string())?
            .join()
            .map_err(|e| e.to_string())?;
        let (kx, ky) = (w as f64 / sw as f64, h as f64 / sh as f64);
        let mut words = vec![];
        for line in result.Lines().map_err(|e| e.to_string())? {
            let first = words.len();
            for word in line.Words().map_err(|e| e.to_string())? {
                let text: String = word
                    .Text()
                    .map_err(|e| e.to_string())?
                    .to_string()
                    .chars()
                    .map(|c| if c.is_control() { ' ' } else { c })
                    .collect();
                let text = text.trim().to_owned();
                let r = word.BoundingRect().map_err(|e| e.to_string())?;
                if text.is_empty() {
                    continue;
                }
                let clamp = |v: f64, hi: u32| v.max(0.0).min(hi as f64) as u32;
                words.push(Word {
                    text,
                    x0: clamp((r.X as f64 * kx).floor(), w),
                    y0: clamp((r.Y as f64 * ky).floor(), h),
                    x1: clamp(((r.X + r.Width) as f64 * kx).ceil(), w),
                    y1: clamp(((r.Y + r.Height) as f64 * ky).ceil(), h),
                });
            }
            // The engine boxes each word tightly, so heights differ ("green" vs "library"). A text layer
            // built from them gets a different baseline per word and readers split the line.
            // Give every word of one engine line the same vertical extent.
            if let (Some(top), Some(bottom)) = (
                words[first..].iter().map(|x| x.y0).min(),
                words[first..].iter().map(|x| x.y1).max(),
            ) {
                for x in &mut words[first..] {
                    x.y0 = top;
                    x.y1 = bottom;
                }
            }
        }
        let text = result.Text().map_err(|e| e.to_string())?.to_string();
        Ok((text, words))
    }

    fn stream(lang: &str) -> Result<(), String> {
        let mut input = std::io::stdin().lock();
        let mut head = vec![];
        let mut byte = [0u8; 1];
        while head.len() < 32 {
            input.read_exact(&mut byte).map_err(|e| e.to_string())?;
            if byte[0] == b'\n' {
                break;
            }
            head.push(byte[0]);
        }
        let head = String::from_utf8(head).map_err(|_| "invalid header")?;
        let mut it = head.split(' ').map(|v| v.parse::<u32>());
        let (w, h) = match (it.next(), it.next(), it.next()) {
            (Some(Ok(w)), Some(Ok(h)), None) if w <= 16384 && h <= 16384 => (w, h),
            _ => return Err("invalid header".into()),
        };
        let mut rgb = vec![0u8; 3 * w as usize * h as usize];
        input.read_exact(&mut rgb).map_err(|e| e.to_string())?;
        let (engine, _) = engine(lang)?;
        let (_, words) = recognize(&engine, w, h, &rgb)?;
        let mut out = std::io::stdout().lock();
        for x in words {
            writeln!(out, "{}\t{}\t{}\t{}\t{}", x.x0, x.y0, x.x1, x.y1, x.text)
                .map_err(|e| e.to_string())?;
        }
        Ok(())
    }

    fn package_identity() -> String {
        let mut len = 0u32;
        let r = unsafe { GetCurrentPackageFullName(&mut len, None) };
        if r == WIN32_ERROR(15700) {
            "none (APPMODEL_ERROR_NO_PACKAGE 15700): unpackaged desktop process".into()
        } else if r == ERROR_INSUFFICIENT_BUFFER {
            "present".into()
        } else {
            format!("unknown (code {})", r.0)
        }
    }

    fn decode(path: &str) -> Result<(u32, u32, Vec<u8>), String> {
        let file = std::fs::File::open(path).map_err(|e| e.to_string())?;
        let mut decoder = png::Decoder::new(std::io::BufReader::new(file));
        decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
        let mut reader = decoder.read_info().map_err(|e| e.to_string())?;
        let mut buf = vec![0; reader.output_buffer_size().ok_or("png too large")?];
        let info = reader.next_frame(&mut buf).map_err(|e| e.to_string())?;
        let data = &buf[..info.buffer_size()];
        let n = match info.color_type {
            png::ColorType::Grayscale => 1,
            png::ColorType::GrayscaleAlpha => 2,
            png::ColorType::Rgb => 3,
            png::ColorType::Rgba => 4,
            png::ColorType::Indexed => return Err("indexed png not expanded".into()),
        };
        let mut rgb = Vec::with_capacity(3 * info.width as usize * info.height as usize);
        for px in data.chunks(n) {
            match n {
                1 | 2 => rgb.extend_from_slice(&[px[0], px[0], px[0]]),
                _ => rgb.extend_from_slice(&px[..3]),
            }
        }
        Ok((info.width, info.height, rgb))
    }

    fn diag(path: &str, phrase: &str) -> Result<(), String> {
        let (w, h, rgb) = decode(path)?;
        let langs = languages()?;
        let (engine, tag) = engine("eng")?;
        let started = std::time::Instant::now();
        let (text, words) = recognize(&engine, w, h, &rgb)?;
        let ms = started.elapsed().as_millis() as u64;
        let found = text
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .to_lowercase()
            .contains(&phrase.to_lowercase());
        let report = serde_json::json!({
            "os": std::env::var("OS").unwrap_or_default(),
            "package_identity": package_identity(),
            "available_languages": langs,
            "engine_language": tag,
            "max_image_dimension": OcrEngine::MaxImageDimension().map_err(|e| e.to_string())?,
            "image": [w, h],
            "recognize_ms": ms,
            "text": text,
            "phrase": phrase,
            "phrase_found": found,
            "words": words.iter().map(|x| serde_json::json!({"text": x.text, "box": [x.x0, x.y0, x.x1, x.y1]})).collect::<Vec<_>>(),
        });
        println!("{}", serde_json::to_string_pretty(&report).map_err(|e| e.to_string())?);
        Ok(())
    }
}
