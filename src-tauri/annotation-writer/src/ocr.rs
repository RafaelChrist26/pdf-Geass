//! Search layer only. Never called by the pixel-redaction writer.
use crate::{
    font,
    pages::{attr, load, serialize},
    Result,
};
use lopdf::{Dictionary, Object, Stream};
use serde::{Deserialize, Serialize};
use std::fmt::Write;
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Word {
    pub rect: [f64; 4],
    pub text: String,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Page {
    pub axes: [[f64; 2]; 3],
    pub words: Vec<Word>,
}
pub fn add_layer(source: &[u8], layers: &[Page]) -> Result<Vec<u8>> {
    let mut doc = load(source)?;
    let pages = doc.get_pages();
    if pages.len() != layers.len() || layers.iter().all(|p| p.words.is_empty()) {
        return Err("Tidak ada teks OCR atau jumlah halaman tidak sesuai".into());
    }
    for (&id, p) in pages.values().zip(layers) {
        if p.words.is_empty() {
            continue;
        }
        if p.words.len() > 32768
            || p.axes
                .iter()
                .flatten()
                .any(|v| !v.is_finite() || v.abs() > 1e7)
        {
            return Err("Geometri OCR tidak valid".into());
        }
        let [o, u, v] = p.axes;
        let dx = [u[0] - o[0], u[1] - o[1]];
        let dy = [v[0] - o[0], v[1] - o[1]];
        let text = p.words.iter().map(|w| w.text.as_str()).collect::<String>();
        let face = font::embed(&mut doc, &text)?;
        let mut res = match attr(&doc, id, b"Resources")? {
            Some(obj) => doc.dereference(&obj)?.1.as_dict()?.clone(),
            None => Dictionary::new(),
        };
        let mut fonts = if res.has(b"Font") {
            doc.dereference(res.get(b"Font")?)?.1.as_dict()?.clone()
        } else {
            Dictionary::new()
        };
        let mut n = 0;
        let key = loop {
            let k = format!("IgOCR{n}");
            if !fonts.has(k.as_bytes()) {
                break k;
            }
            n += 1
        };
        fonts.set(key.as_bytes(), face.id);
        res.set("Font", fonts);
        let mut ops = format!("\nQ\nq BT /{key} 1 Tf 3 Tr\n");
        for w in &p.words {
            let [l, t, r, b] = w.rect;
            if !w
                .rect
                .iter()
                .all(|v| v.is_finite() && (0.0..=1.0).contains(v))
                || l >= r
                || t >= b
                || w.text.is_empty()
                || w.text.len() > 4096
            {
                return Err("Kotak kata tidak valid".into());
            }
            let (hex, width) = face.encode(&w.text)?;
            if width <= 0 {
                return Err("Lebar teks OCR tidak valid".into());
            }
            let sx = (r - l) * 1000. / width as f64;
            let sy = (b - t) / (face.ascent - face.descent) as f64;
            let baseline = b + sy * face.descent as f64;
            writeln!(
                ops,
                "{:.7} {:.7} {:.7} {:.7} {:.7} {:.7} Tm <{hex}> Tj",
                dx[0] * sx,
                dx[1] * sx,
                -dy[0] * sy,
                -dy[1] * sy,
                o[0] + l * dx[0] + baseline * dy[0],
                o[1] + l * dx[1] + baseline * dy[1]
            )?;
        }
        ops.push_str("ET Q\n");
        let mut seq = vec![doc
            .add_object(Stream::new(Dictionary::new(), b"q\n".to_vec()))
            .into()];
        seq.extend(doc.get_page_contents(id).into_iter().map(Object::Reference));
        seq.push(
            doc.add_object(Stream::new(Dictionary::new(), ops.into_bytes()))
                .into(),
        );
        let pd = doc.get_dictionary_mut(id)?;
        pd.set("Resources", res);
        pd.set("Contents", seq)
    }
    serialize(doc, pages.len())
}
