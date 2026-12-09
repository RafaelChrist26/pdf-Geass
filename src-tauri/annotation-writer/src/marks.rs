use crate::{font, Result};
use lopdf::{dictionary, Dictionary, Document, IncrementalDocument, Object, Stream};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, HashSet},
    fmt::Write,
};

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Mark {
    pub page: u32,
    pub id: String,
    pub kind: String,
    pub points: Vec<[f32; 2]>,
    pub text: String,
}
fn nums(values: impl IntoIterator<Item = f32>) -> Object {
    Object::Array(values.into_iter().map(Object::from).collect())
}
fn validate(m: &Mark) -> Result<()> {
    if m.id.is_empty()
        || m.id.len() > 80
        || !m.id.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-')
        || m.text.len() > 4096
        || m.points.len() > 8192
        || !m
            .points
            .iter()
            .flatten()
            .all(|v| v.is_finite() && v.abs() < 1e6)
    {
        return Err("Data anotasi tidak valid".into());
    }
    let n = m.points.len();
    let ok = match m.kind.as_str() {
        "Ink" => n >= 2,
        "Polygon" => n >= 3,
        "Highlight" | "Underline" | "StrikeOut" => n >= 2 && n % 2 == 0,
        "FreeText" | "Text" | "Line" | "Square" | "Circle" => n == 2,
        _ => false,
    };
    if !ok {
        return Err("Geometri atau jenis anotasi tidak didukung".into());
    }
    Ok(())
}
fn annotation(doc: &mut Document, m: &Mark) -> Result<Dictionary> {
    let mut l = f32::MAX;
    let mut b = f32::MAX;
    let mut r = f32::MIN;
    let mut t = f32::MIN;
    for &[x, y] in &m.points {
        l = l.min(x);
        r = r.max(x);
        b = b.min(y);
        t = t.max(y)
    }
    if m.kind == "FreeText" {
        return font::freetext(doc, [l, b, r, t], &m.text);
    }
    // The border stroke, including vertical/horizontal lines, must fit the AP's bounding box.
    l -= 1.5;
    b -= 1.5;
    r += 1.5;
    t += 1.5;
    let mut a = dictionary! {"Type"=>"Annot","Subtype"=>Object::Name(m.kind.as_bytes().into()),"F"=>4,"Contents"=>font::unicode(&m.text),"Rect"=>nums([l,b,r,t]),
    "C"=>nums([0.02,0.48,0.31]),"BS"=>dictionary!{"W"=>2}};
    let mut res = Dictionary::new();
    let mut ops = String::from("q 0.02 0.48 0.31 RG 0.02 0.48 0.31 rg 2 w 1 J 1 j\n");
    let pts = || nums(m.points.iter().flatten().copied());
    match m.kind.as_str() {
        "Line" | "Polygon" | "Ink" => {
            match m.kind.as_str() {
                "Line" => a.set("L", pts()),
                "Polygon" => a.set("Vertices", pts()),
                _ => a.set("InkList", vec![pts()]),
            };
            for (i, &[x, y]) in m.points.iter().enumerate() {
                writeln!(
                    ops,
                    "{:.4} {:.4} {}",
                    x - l,
                    y - b,
                    if i == 0 { "m" } else { "l" }
                )?
            }
            if m.kind == "Polygon" {
                ops.push_str("h ")
            }
            ops.push_str("S");
        }
        "Highlight" | "Underline" | "StrikeOut" => {
            let mut quads = vec![];
            if m.kind == "Highlight" {
                res.set(
                    "ExtGState",
                    dictionary! {"GS"=>dictionary!{"Type"=>"ExtGState","BM"=>"Multiply","ca"=>0.5}},
                );
                ops.push_str("/GS gs\n")
            }
            for pair in m.points.chunks_exact(2) {
                let ([x, y], [u, v]) = (pair[0], pair[1]);
                let (x0, x1, y0, y1) = (x.min(u), x.max(u), y.min(v), y.max(v));
                if x0 == x1 || y0 == y1 {
                    return Err("Seleksi teks kosong".into());
                }
                quads.extend([x0, y1, x1, y1, x0, y0, x1, y0]);
                if m.kind == "Highlight" {
                    writeln!(
                        ops,
                        "{:.4} {:.4} {:.4} {:.4} re f",
                        x0 - l,
                        y0 - b,
                        x1 - x0,
                        y1 - y0
                    )?
                } else {
                    let h = if m.kind == "Underline" {
                        y0
                    } else {
                        (y0 + y1) / 2.
                    } - b;
                    writeln!(ops, "{:.4} {h:.4} m {:.4} {h:.4} l S", x0 - l, x1 - l)?
                }
            }
            a.set("QuadPoints", nums(quads));
        }
        "Text" | "Square" => {
            let w = r - l - 3.;
            let h = t - b - 3.;
            if m.kind == "Text" {
                writeln!(
                    ops,
                    "1.5 1.5 {w:.4} {h:.4} re f 1 1 1 RG 1 w 4 5 m {w:.4} 5 l S"
                )?
            } else {
                writeln!(ops, "1.5 1.5 {w:.4} {h:.4} re S")?
            }
        }
        "Circle" => {
            let (rx, ry) = ((r - l - 3.) / 2., (t - b - 3.) / 2.);
            let (cx, cy) = (rx + 1.5, ry + 1.5);
            let k = 0.5522848;
            writeln!(ops, "{:.4} {cy:.4} m", cx + rx)?;
            for [x, y, u, v, e, f] in [
                [1., k, k, 1., 0., 1.],
                [-k, 1., -1., k, -1., 0.],
                [-1., -k, -k, -1., 0., -1.],
                [k, -1., 1., -k, 1., 0.],
            ] {
                writeln!(
                    ops,
                    "{:.4} {:.4} {:.4} {:.4} {:.4} {:.4} c",
                    cx + rx * x,
                    cy + ry * y,
                    cx + rx * u,
                    cy + ry * v,
                    cx + rx * e,
                    cy + ry * f
                )?
            }
            ops.push_str("h S");
        }
        _ => return Err("Jenis tidak dikenal".into()),
    }
    ops.push_str("\nQ");
    let ap=doc.add_object(Stream::new(dictionary!{"Type"=>"XObject","Subtype"=>"Form","BBox"=>nums([0.,0.,r-l,t-b]),"Resources"=>res},ops.into_bytes()));
    a.set("AP", dictionary! {"N"=>ap});
    Ok(a)
}
pub fn batch(input: &[u8], marks: &[Mark]) -> Result<Vec<u8>> {
    if marks.is_empty() || marks.len() > 2048 {
        return Err("Tidak ada perubahan atau terlalu banyak anotasi".into());
    }
    let trimmed = input.trim_ascii_end();
    if !trimmed.ends_with(b"%%EOF") {
        return Err("PDF terpotong".into());
    }
    let mut inc: IncrementalDocument = input.try_into()?;
    let prev = inc.get_prev_documents();
    let catalog = prev.catalog()?;
    if prev.is_encrypted()
        || prev.encryption_state.is_some()
        || prev.xref_start == 0
        || catalog.has(b"Perms")
        || prev
            .objects
            .values()
            .filter_map(|o| o.as_dict().ok())
            .any(|d| {
                d.has(b"ByteRange") || d.get(b"FT").and_then(Object::as_name).ok() == Some(b"Sig")
            })
    {
        return Err("PDF terenkripsi, bertanda tangan, atau rusak tidak dapat dianotasi".into());
    }
    let pages = prev.get_pages();
    let mut groups = BTreeMap::new();
    let mut ids = HashSet::new();
    for mark in marks {
        validate(mark)?;
        if !ids.insert(&mark.id) {
            return Err("ID anotasi ganda".into());
        }
        let page = *pages
            .get(&mark.page.checked_add(1).ok_or("Halaman tidak valid")?)
            .ok_or("Halaman tidak ada")?;
        groups.entry(page).or_insert_with(Vec::new).push(mark);
    }
    for (page, group) in groups {
        let prev = inc.get_prev_documents();
        let d = prev.get_object(page)?.as_dict()?;
        let mut list = if d.has(b"Annots") {
            prev.dereference(d.get(b"Annots")?)?.1.as_array()?.clone()
        } else {
            vec![]
        };
        inc.opt_clone_object_to_new_document(page)?;
        let doc = &mut inc.new_document;
        for mark in group {
            let mut a = annotation(doc, mark)?;
            a.set("NM", Object::string_literal(mark.id.clone()));
            a.set("P", page);
            let id = doc.add_object(a);
            list.push(id.into())
        }
        doc.get_object_mut(page)?.as_dict_mut()?.set("Annots", list);
    }
    let mut candidate = vec![];
    inc.save_to(&mut candidate)?;
    if candidate.len() <= input.len() || !candidate.starts_with(input) {
        return Err("Prefix PDF berubah".into());
    }
    Ok(candidate)
}
/// Verify the on-disk candidate in a fresh writer process before publication.
pub fn verify(input: &[u8], base_len: usize, marks: &[Mark]) -> Result<()> {
    // Recheck the two EOF records and the pointer in the writer-generated xref.
    // lopdf removes Prev from the merged trailer when opening a document.
    fn start(pdf: &[u8]) -> Result<usize> {
        let tail = pdf
            .trim_ascii_end()
            .strip_suffix(b"%%EOF")
            .ok_or("EOF hilang")?
            .trim_ascii_end();
        let pos = tail
            .windows(9)
            .rposition(|s| s == b"startxref")
            .ok_or("startxref hilang")?;
        Ok(std::str::from_utf8(tail[pos + 9..].trim_ascii())?.parse()?)
    }
    let base = input.get(..base_len).ok_or("Prefix rusak")?;
    let prev = start(base)?;
    let offset = start(input)?;
    if prev >= base_len || offset < base_len || offset >= input.len() {
        return Err("Offset revisi tidak valid".into());
    }
    let xref = &input[offset..];
    let p = xref
        .windows(5)
        .position(|w| w == b"/Prev")
        .ok_or("Referensi revisi sebelumnya hilang")?;
    let field = xref[p + 5..].trim_ascii_start();
    let digits = field.iter().take_while(|c| c.is_ascii_digit()).count();
    if digits == 0 || std::str::from_utf8(&field[..digits])?.parse::<usize>()? != prev {
        return Err("Referensi revisi sebelumnya salah".into());
    }
    let doc = Document::load_mem(input)?;
    if doc.xref_start != offset || marks.is_empty() {
        return Err("Revisi tidak valid".into());
    }
    let pages = doc.get_pages();
    for m in marks {
        validate(m)?;
        let page = *pages
            .get(&m.page.checked_add(1).ok_or("Halaman tidak valid")?)
            .ok_or("Halaman hilang")?;
        let mut found = 0;
        for a in doc.get_page_annotations(page)? {
            if a.get(b"NM").and_then(Object::as_str).ok() == Some(m.id.as_bytes()) {
                if a.get(b"Subtype")?.as_name()? != m.kind.as_bytes()
                    || lopdf::decode_text_string(a.get(b"Contents")?)? != m.text
                {
                    return Err("Isi anotasi berubah".into());
                }
                doc.dereference(a.get(b"AP")?.as_dict()?.get(b"N")?)?
                    .1
                    .as_stream()?;
                found += 1;
            }
        }
        if found != 1 {
            return Err("Anotasi hilang atau ganda".into());
        }
    }
    Ok(())
}
