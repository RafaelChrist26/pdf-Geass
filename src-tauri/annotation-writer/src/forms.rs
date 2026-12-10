//! Flat AcroForm fields and their page widgets. XFA, actions and unsupported
//! field hierarchies fail closed; a widget is not a page-content overlay.
use crate::{
    font,
    pages::{attr, bounds, serialize, Request},
    Result,
};
use lopdf::{decode_text_string, dictionary, Dictionary, Document, Object, ObjectId, Stream};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};
use std::fmt::Write;

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FieldEdit {
    pub kind: String,
    pub name: String,
    pub value: String,
    pub choices: Vec<String>,
}
fn resolved<'a>(d: &'a Document, o: &'a Object) -> Result<&'a Object> {
    Ok(d.dereference(o)?.1)
}
fn entries(d: &Document, owner: &Dictionary, k: &[u8]) -> Result<Vec<Object>> {
    if !owner.has(k) {
        return Ok(vec![]);
    }
    Ok(resolved(d, owner.get(k)?)?.as_array()?.clone())
}
fn nested(d: &Document, owner: &Dictionary, k: &[u8]) -> Result<Dictionary> {
    if !owner.has(k) {
        return Ok(Dictionary::new());
    }
    Ok(resolved(d, owner.get(k)?)?.as_dict()?.clone())
}
fn arr(r: [f32; 4]) -> Vec<Object> {
    r.into_iter().map(Object::from).collect()
}
fn legal(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 100
        && s.bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"_-".contains(&c))
}
fn widgets(d: &Document, id: ObjectId) -> Result<Vec<ObjectId>> {
    let f = d.get_dictionary(id)?;
    if f.get(b"Subtype").and_then(Object::as_name).ok() == Some(b"Widget") {
        return Ok(vec![id]);
    }
    let kids = entries(d, f, b"Kids")?;
    if kids.is_empty() {
        return Err("Field tanpa widget tidak didukung".into());
    }
    kids.iter()
        .map(|o| {
            let kid = o.as_reference()?;
            let w = d.get_dictionary(kid)?;
            if w.get(b"Subtype")?.as_name()? != b"Widget"
                || w.has(b"T")
                || w.get(b"Parent")?.as_reference()? != id
            {
                return Err("Hierarki field tidak didukung".into());
            }
            Ok(kid)
        })
        .collect()
}
fn xform(d: &mut Document, w: f32, h: f32, paint: &str) -> ObjectId {
    d.add_object(Stream::new(dictionary!{"Type"=>"XObject","Subtype"=>"Form","BBox"=>arr([0.,0.,w,h]),"Resources"=>Dictionary::new()},paint.as_bytes().to_vec()))
}
fn basic_ap(d: &mut Document, r: [f32; 4], on: bool) -> ObjectId {
    let (w, h) = (r[2] - r[0], r[3] - r[1]);
    let mut s = format!(
        "q 1 g 0 0 {w:.4} {h:.4} re f 0 G 1 w 0.5 0.5 {:.4} {:.4} re S ",
        w - 1.,
        h - 1.
    );
    if on {
        write!(s, "0.02 0.48 0.31 rg 2 2 {:.4} {:.4} re f ", w - 4., h - 4.).unwrap()
    }
    s.push('Q');
    xform(d, w, h, &s)
}
fn text_ap(d: &mut Document, r: [f32; 4], value: &str) -> Result<Object> {
    if value.is_empty() {
        return Ok(dictionary! {"N"=>basic_ap(d,r,false)}.into());
    }
    Ok(font::freetext(d, r, value)?.get(b"AP")?.clone())
}
fn checked_choices(f: &FieldEdit) -> Result<()> {
    if f.choices.len() > 64
        || f.choices.is_empty()
        || f.choices.iter().any(|s| !legal(s) || s == "Off")
        || f.choices.iter().collect::<HashSet<_>>().len() != f.choices.len()
    {
        return Err("Pilihan harus unik (huruf/angka/-/_)".into());
    }
    Ok(())
}
fn create(
    d: &mut Document,
    form: &mut Dictionary,
    fields: &mut Vec<Object>,
    req: &Request,
    f: &FieldEdit,
) -> Result<()> {
    if !legal(&f.name) {
        return Err("Nama field harus unik (huruf/angka/-/_)".into());
    }
    for o in fields.iter() {
        if decode_text_string(d.get_dictionary(o.as_reference()?)?.get(b"T")?)? == f.name {
            return Err("Nama field sudah ada".into());
        }
    }
    let &[n] = req.pages.as_slice() else {
        return Err("Pilih satu halaman widget".into());
    };
    let page = *d.get_pages().get(&n).ok_or("Halaman tidak ada")?;
    let r = req.rect.ok_or("Rect widget diperlukan")?;
    let media = bounds(d, attr(d, page, b"MediaBox")?.ok_or("MediaBox hilang")?)?;
    if !r.iter().all(|v| v.is_finite())
        || r[2] - r[0] <= 5.
        || r[3] - r[1] <= 5.
        || r[0] < media[0]
        || r[1] < media[1]
        || r[2] > media[2]
        || r[3] > media[3]
    {
        return Err("Rect widget tidak valid".into());
    }
    let (ft, flags) = match f.kind.as_str() {
        "text" => ("Tx", 0),
        "checkbox" => ("Btn", 0),
        "radio" => {
            checked_choices(f)?;
            if f.choices.len() < 2 {
                return Err("Perlu dua tombol radio".into());
            }
            ("Btn", 1 << 15)
        }
        "dropdown" => {
            checked_choices(f)?;
            ("Ch", 1 << 17)
        }
        _ => return Err("Jenis field tidak didukung".into()),
    };
    let mut field = dictionary! {"FT"=>ft,"Ff"=>flags,"T"=>font::unicode(&f.name)};
    if ft != "Btn" {
        let mut dr = nested(d, form, b"DR")?;
        let mut fonts = nested(d, &dr, b"Font")?;
        let mut idx = 0;
        while fonts.has(format!("IgHelv{idx}").as_bytes()) {
            idx += 1
        }
        let name = format!("IgHelv{idx}");
        let helv=d.add_object(dictionary!{"Type"=>"Font","Subtype"=>"Type1","BaseFont"=>"Helvetica","Encoding"=>"WinAnsiEncoding"});
        fonts.set(name.as_bytes(), helv);
        dr.set("Font", fonts);
        form.set("DR", dr);
        field.set("DA", Object::string_literal(format!("/{name} 12 Tf 0 g")));
    }
    if ft == "Ch" {
        field.set(
            "Opt",
            f.choices
                .iter()
                .map(|s| font::unicode(s))
                .collect::<Vec<_>>(),
        )
    }
    let id = d.add_object(field);
    let mut children = vec![];
    let mut annots = entries(d, d.get_dictionary(page)?, b"Annots")?;
    let num = if f.kind == "radio" {
        f.choices.len()
    } else {
        1
    };
    let width = (r[2] - r[0]) / num as f32;
    if width <= 5. {
        return Err("Widget terlalu sempit".into());
    }
    for i in 0..num {
        let box_ = [
            r[0] + i as f32 * width,
            r[1],
            r[0] + (i + 1) as f32 * width,
            r[3],
        ];
        let mut widget = dictionary! {"Type"=>"Annot","Subtype"=>"Widget","Parent"=>id,"P"=>page,"Rect"=>arr(box_),"F"=>4};
        if ft == "Btn" {
            let name = if f.kind == "radio" {
                f.choices[i].as_str()
            } else {
                "Yes"
            };
            let mut states = dictionary! {"Off"=>basic_ap(d,box_,false)};
            states.set(name, basic_ap(d, box_, true));
            widget.set("AP", dictionary! {"N"=>states});
            widget.set("AS", "Off")
        } else {
            widget.set("AP", text_ap(d, box_, "")?)
        }
        let widget = d.add_object(widget);
        children.push(widget.into());
        annots.push(widget.into())
    }
    d.get_dictionary_mut(page)?.set("Annots", annots);
    d.get_dictionary_mut(id)?.set("Kids", children);
    fields.push(id.into());
    fill(d, id, f)
}
pub(crate) fn fill(d: &mut Document, id: ObjectId, f: &FieldEdit) -> Result<()> {
    let field = d.get_dictionary(id)?.clone();
    let ft = field.get(b"FT")?.as_name()?;
    let flags = if field.has(b"Ff") {
        field.get(b"Ff")?.as_i64()?
    } else {
        0
    };
    if flags & 1 != 0 || field.has(b"AA") || field.has(b"A") {
        return Err("Field read-only atau memiliki aksi".into());
    }
    let ids = widgets(d, id)?;
    for &kid in &ids {
        let w = d.get_dictionary(kid)?;
        if w.has(b"A") || w.has(b"AA") {
            return Err("Aksi widget tidak didukung".into());
        }
    }
    if ft == b"Btn" {
        if flags & (1 << 16) != 0 {
            return Err("Push button tidak didukung".into());
        }
        let val = if f.value.is_empty() {
            "Off"
        } else {
            f.value.as_str()
        };
        let mut found = false;
        for kid in ids {
            let w = d.get_dictionary(kid)?;
            let n = nested(d, &nested(d, w, b"AP")?, b"N")?;
            if !n.has(b"Off") {
                return Err("Appearance Off hilang".into());
            }
            let chosen = if n.has(val.as_bytes()) {
                found = true;
                val
            } else {
                "Off"
            };
            d.get_dictionary_mut(kid)?
                .set("AS", Object::Name(chosen.as_bytes().to_vec()))
        }
        if !found {
            return Err("Nilai tombol tidak tersedia".into());
        }
        d.get_dictionary_mut(id)?
            .set("V", Object::Name(val.as_bytes().to_vec()));
    } else {
        if ft == b"Ch" {
            if flags & (1 << 17) == 0 || flags & (1 << 21) != 0 {
                return Err("Hanya dropdown satu pilihan".into());
            }
            let opts = entries(d, &field, b"Opt")?
                .iter()
                .map(decode_text_string)
                .collect::<lopdf::Result<Vec<_>>>()?;
            if !f.value.is_empty() && !opts.contains(&f.value) {
                return Err("Nilai di luar pilihan".into());
            }
            d.get_dictionary_mut(id)?.remove(b"I");
        } else if ft != b"Tx"
            || flags & ((1 << 12) | (1 << 13) | (1 << 20) | (1 << 24) | (1 << 25)) != 0
        {
            return Err("Hanya text field satu baris".into());
        }
        if field.has(b"MaxLen")
            && f.value.chars().count() as i64 > field.get(b"MaxLen")?.as_i64()?
        {
            return Err("Nilai melampaui MaxLen".into());
        }
        for kid in ids {
            let r = bounds(d, d.get_dictionary(kid)?.get(b"Rect")?.clone())?;
            let ap = text_ap(d, r, &f.value)?;
            d.get_dictionary_mut(kid)?.set("AP", ap)
        }
        d.get_dictionary_mut(id)?.set("V", font::unicode(&f.value));
    }
    Ok(())
}

fn flatten(d: &mut Document, fields: &[Object]) -> Result<()> {
    let mut widgets_left = HashSet::new();
    for f in fields {
        for kid in widgets(d, f.as_reference()?)? {
            if !widgets_left.insert(kid) {
                return Err("Widget ganda".into());
            }
        }
    }
    let pages = d.get_pages();
    for &page in pages.values() {
        let old = entries(d, d.get_dictionary(page)?, b"Annots")?;
        let mut keep = vec![];
        let mut draw = String::new();
        let mut res = match attr(d, page, b"Resources")? {
            Some(r) => resolved(d, &r)?.as_dict()?.clone(),
            None => Dictionary::new(),
        };
        let mut xo = nested(d, &res, b"XObject")?;
        for o in old {
            let w = resolved(d, &o)?.as_dict()?;
            if w.get(b"Subtype")?.as_name()? != b"Widget" {
                keep.push(o);
                continue;
            }
            if !widgets_left.remove(&o.as_reference()?) {
                return Err("Widget yatim".into());
            }
            if w.get(b"F").and_then(Object::as_i64).unwrap_or(0) & 35 != 0 {
                return Err("Widget tersembunyi tidak di-flatten".into());
            }
            let r = bounds(d, w.get(b"Rect")?.clone())?;
            let ap = nested(d, w, b"AP")?;
            let normal = ap.get(b"N")?;
            let stream_id = match resolved(d, normal)? {
                Object::Stream(_) => normal.as_reference()?,
                Object::Dictionary(states) => {
                    states.get(w.get(b"AS")?.as_name()?)?.as_reference()?
                }
                _ => return Err("Appearance tidak valid".into()),
            };
            let stream = d.get_object(stream_id)?.as_stream()?;
            if let Ok(m) = stream.dict.get(b"Matrix") {
                let v = m
                    .as_array()?
                    .iter()
                    .map(Object::as_float)
                    .collect::<lopdf::Result<Vec<_>>>()?;
                if v != [1., 0., 0., 1., 0., 0.] {
                    return Err("Matriks appearance belum didukung".into());
                }
            }
            let b = bounds(d, stream.dict.get(b"BBox")?.clone())?;
            if b[2] <= b[0] || b[3] <= b[1] || r[2] <= r[0] || r[3] <= r[1] {
                return Err("BBox widget kosong".into());
            }
            let (sx, sy) = ((r[2] - r[0]) / (b[2] - b[0]), (r[3] - r[1]) / (b[3] - b[1]));
            let mut index = xo.len();
            let key = loop {
                let k = format!("IgWidget{index}");
                if !xo.has(k.as_bytes()) {
                    break k;
                }
                index += 1
            };
            xo.set(key.as_bytes(), stream_id);
            writeln!(
                draw,
                "q {sx:.6} 0 0 {sy:.6} {:.6} {:.6} cm /{key} Do Q",
                r[0] - sx * b[0],
                r[1] - sy * b[1]
            )?;
        }
        if !draw.is_empty() {
            let mut sequence = vec![d
                .add_object(Stream::new(Dictionary::new(), b"q\n".to_vec()))
                .into()];
            sequence.extend(d.get_page_contents(page).into_iter().map(Object::Reference));
            sequence.push(
                d.add_object(Stream::new(
                    Dictionary::new(),
                    format!("\nQ\n{draw}").into_bytes(),
                ))
                .into(),
            );
            res.set("XObject", xo);
            let p = d.get_dictionary_mut(page)?;
            p.set("Resources", res);
            p.set("Contents", sequence);
            p.set("Annots", keep)
        }
    }
    if !widgets_left.is_empty() {
        return Err("Widget tanpa halaman".into());
    }
    d.catalog_mut()?.remove(b"AcroForm");
    Ok(())
}

// Deliberately not a JS engine: exactly one checked integer operation, no scripting,
// callbacks, host functions, filesystem, clock or network, and no embedded actions.
fn calculated(d: &Document, fields: &[Object], r: &Request) -> Result<FieldEdit> {
    let e = r.content.as_ref().ok_or("Expression required")?;
    if e.value.len() > 256 || !legal(&e.original) {
        return Err("Invalid target/expression".into());
    }
    let mut values = BTreeMap::new();
    for o in fields {
        let f = d.get_dictionary(o.as_reference()?)?;
        let n = decode_text_string(f.get(b"T")?)?;
        if values.insert(n, f).is_some() {
            return Err("Duplicate field".into());
        }
    }
    let number = |key: &str| -> Result<i64> {
        if let Ok(v) = key.parse::<i64>() {
            return Ok(v);
        }
        let f = values.get(key).ok_or("Unknown operand")?;
        if f.get(b"FT")?.as_name()? != b"Tx" {
            return Err("Text field required".into());
        }
        Ok(decode_text_string(f.get(b"V")?)?.parse()?)
    };
    let fields = e.value.split_ascii_whitespace().collect::<Vec<_>>();
    let n = match fields.as_slice() {
        [a] => number(a)?,
        [a, op, b] => {
            let (a, b) = (number(a)?, number(b)?);
            match *op {
                "+" => a.checked_add(b),
                "-" => a.checked_sub(b),
                "*" => a.checked_mul(b),
                "/" if b != 0 && a.checked_rem(b) == Some(0) => a.checked_div(b),
                _ => None,
            }
            .ok_or("Not an exact integer result")?
        }
        _ => return Err("Use A op B with spaces".into()),
    };
    if e.min.is_some_and(|v| n < v) || e.max.is_some_and(|v| n > v) {
        return Err("Outside validation range".into());
    }
    Ok(FieldEdit {
        kind: "text".into(),
        name: e.original.clone(),
        value: n.to_string(),
        choices: vec![],
    })
}
pub fn apply(mut d: Document, r: &Request) -> Result<Vec<u8>> {
    let count = d.get_pages().len();
    let mut form = nested(&d, d.catalog()?, b"AcroForm")?;
    if form.has(b"XFA") || form.has(b"CO") || d.catalog()?.has(b"StructTreeRoot") {
        return Err("XFA, struktur tag atau kalkulasi tidak didukung".into());
    }
    let mut fields = entries(&d, &form, b"Fields")?;
    if fields.len() > 2048 {
        return Err("Terlalu banyak field".into());
    }
    if r.op == "flatten" {
        if fields.is_empty() {
            return Err("Tidak ada field".into());
        }
        flatten(&mut d, &fields)?
    } else {
        let computed = if r.op == "calculate" {
            Some(calculated(&d, &fields, r)?)
        } else {
            None
        };
        let f = computed
            .as_ref()
            .or(r.form.as_ref())
            .ok_or("Data field diperlukan")?;
        if f.value.len() > 4096 {
            return Err("Isi field terlalu panjang".into());
        }
        if r.op == "create" {
            create(&mut d, &mut form, &mut fields, r, f)?
        } else {
            let mut names = BTreeMap::new();
            for o in &fields {
                let id = o.as_reference()?;
                let field = d.get_dictionary(id)?;
                if names
                    .insert(decode_text_string(field.get(b"T")?)?, id)
                    .is_some()
                {
                    return Err("Nama field ambigu".into());
                }
            }
            fill(
                &mut d,
                *names.get(&f.name).ok_or("Field tidak ditemukan")?,
                f,
            )?
        }
        form.set("Fields", fields);
        let id = d.add_object(form);
        d.catalog_mut()?.set("AcroForm", id)
    }
    serialize(d, count)
}
