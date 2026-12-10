use crate::{
    font,
    pages::{attr, bounds, serialize, Request},
    Result,
};
use lopdf::{Dictionary, Document, Object, ObjectId, Stream};
use std::collections::HashSet;

fn list(d: &Document, p: ObjectId, key: &[u8]) -> Result<Vec<Object>> {
    let page = d.get_dictionary(p)?;
    if !page.has(key) {
        return Ok(vec![]);
    }
    let o = page.get(key)?;
    match d.dereference(o)?.1 {
        Object::Stream(_) if key == b"Contents" => Ok(vec![o.clone()]),
        Object::Array(a) => Ok(a.clone()),
        _ => Err("Unsupported page array".into()),
    }
}
fn stream(d: &mut Document, s: String) -> Object {
    d.add_object(Stream::new(Dictionary::new(), s.into_bytes()))
        .into()
}
pub fn apply(mut d: Document, r: &Request) -> Result<Vec<u8>> {
    let pages = d.get_pages();
    let value = &r.content.as_ref().ok_or("Missing decoration")?.value;
    let mut seen = HashSet::new();
    if r.pages.is_empty() || r.pages.len() > 100 || value.is_empty() || value.len() > 120 {
        return Err("Select 1–100 pages and a short value".into());
    }
    for (i, n) in r.pages.iter().enumerate() {
        if !seen.insert(n) {
            return Err("Duplicate page".into());
        }
        let &p = pages.get(n).ok_or("Page missing")?;
        if let Some(o) = attr(&d, p, b"Rotate")? {
            if d.dereference(&o)?.1.as_i64()?.rem_euclid(360) != 0 {
                return Err("Rotated decoration placement unsupported".into());
            }
        }
        let bbox = attr(&d, p, b"CropBox")?
            .or(attr(&d, p, b"MediaBox")?)
            .ok_or("No page box")?;
        let [x, y, x1, y1] = bounds(&d, bbox)?;
        let (w, h) = (x1 - x, y1 - y);
        if ![x, y, x1, y1].iter().all(|v| v.is_finite()) || w <= 0. || h <= 0. {
            return Err("Invalid bounds".into());
        }
        let mut old = list(&d, p, b"Contents")?;
        if r.op == "background" {
            let hex = value.strip_prefix('#').unwrap_or(value);
            if hex.len() != 6 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
                return Err("Use RRGGBB".into());
            }
            let c = u32::from_str_radix(hex, 16)?;
            let rgb = [c >> 16, (c >> 8) & 255, c & 255].map(|n| n as f64 / 255.);
            old.insert(
                0,
                stream(
                    &mut d,
                    format!(
                        "q {:.6} {:.6} {:.6} rg {x} {y} {w} {h} re f Q\n",
                        rgb[0], rgb[1], rgb[2]
                    ),
                ),
            );
            d.get_dictionary_mut(p)?.set("Contents", old);
            continue;
        }
        let height = 24f32.min(h / 3.);
        let y0 = match r.op.as_str() {
            "header" => y1 - height,
            "watermark" | "stamp" => (y + y1 - height) / 2.,
            _ => y,
        };
        let rect = [x, y0, x1, y0 + height];
        let text = if r.op == "bates" {
            format!("{value}{:06}", i + 1)
        } else {
            value.clone()
        };
        let mut a = font::freetext(&mut d, rect, &text)?;
        if r.op == "stamp" {
            a.set("Subtype", "Stamp");
            a.set("Name", "Custom");
            a.set("P", p);
            a.remove(b"DA");
            let mut ann = list(&d, p, b"Annots")?;
            ann.push(d.add_object(a).into());
            d.get_dictionary_mut(p)?.set("Annots", ann);
            continue;
        }
        let ap = a.get(b"AP")?.as_dict()?.get(b"N")?.as_reference()?;
        let mut res = match attr(&d, p, b"Resources")? {
            Some(o) => d.dereference(&o)?.1.as_dict()?.clone(),
            None => Dictionary::new(),
        };
        let mut xo = if res.has(b"XObject") {
            res.get_deref(b"XObject", &d)?.as_dict()?.clone()
        } else {
            Dictionary::new()
        };
        let name = (0..=xo.len())
            .map(|i| format!("IgLabel{i}"))
            .find(|s| !xo.has(s.as_bytes()))
            .ok_or("Resource conflict")?;
        xo.set(name.as_bytes(), ap);
        res.set("XObject", xo);
        d.get_dictionary_mut(p)?.set("Resources", res);
        old.insert(0, stream(&mut d, "q\n".into()));
        old.push(stream(
            &mut d,
            format!("\nQ q 1 0 0 1 {x} {y0} cm /{name} Do Q\n"),
        ));
        d.get_dictionary_mut(p)?.set("Contents", old);
    }
    serialize(d, pages.len())
}
