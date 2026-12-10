use crate::{
    font::unicode,
    pages::{load, serialize, Request},
    Result,
};
use lopdf::{decode_text_string, dictionary, Dictionary, Document, Object, ObjectId};
use serde::Serialize;
fn layer(d: &mut Document, i: usize, on: bool) -> Result<()> {
    let mut props = d
        .catalog()?
        .get_deref(b"OCProperties", d)?
        .as_dict()?
        .clone();
    let ocgs = props.get_deref(b"OCGs", d)?.as_array()?;
    let id = ocgs.get(i).ok_or("Layer tidak ada")?.as_reference()?;
    if d.get_dictionary(id)?.get(b"Type")?.as_name()? != b"OCG" {
        return Err("Layer tidak valid".into());
    }
    let mut conf = props.get_deref(b"D", d)?.as_dict()?.clone();
    if conf.has(b"AS") || conf.has(b"RBGroups") || conf.has(b"Locked") {
        return Err("Konfigurasi layer otomatis/terkunci tidak didukung".into());
    }
    for (key, add) in [("ON", on), ("OFF", !on)] {
        let mut a = if conf.has(key.as_bytes()) {
            conf.get_deref(key.as_bytes(), d)?.as_array()?.clone()
        } else {
            vec![]
        };
        for o in &a {
            o.as_reference()?;
        }
        a.retain(|o| o.as_reference().ok() != Some(id));
        if add {
            a.push(id.into());
        }
        conf.set(key, a);
    }
    props.set("D", conf);
    d.catalog_mut()?.set("OCProperties", props);
    Ok(())
}
fn annots(d: &Document, p: ObjectId) -> Result<Vec<Object>> {
    let pg = d.get_dictionary(p)?;
    if !pg.has(b"Annots") {
        return Ok(vec![]);
    }
    Ok(pg.get_deref(b"Annots", d)?.as_array()?.clone())
}
fn markup(a: &Dictionary) -> bool {
    matches!(
        a.get(b"Subtype").and_then(Object::as_name).ok(),
        Some(
            b"Text"
                | b"FreeText"
                | b"Highlight"
                | b"Underline"
                | b"StrikeOut"
                | b"Ink"
                | b"Line"
                | b"Circle"
                | b"Square"
                | b"Polygon"
                | b"Stamp"
        )
    )
}
#[derive(Serialize)]
pub struct Comment {
    page: u32,
    index: usize,
    object: ObjectId,
    parent: Option<ObjectId>,
    contents: String,
    state: Option<String>,
}
pub fn comments(bytes: &[u8]) -> Result<Vec<Comment>> {
    let d = load(bytes)?;
    let mut out = Vec::new();
    let mut total = 0;
    for (p, id) in d.get_pages() {
        for (idx, o) in annots(&d, id)?.iter().enumerate() {
            let id = o.as_reference()?;
            let a = d.get_dictionary(id)?;
            if !markup(a) {
                continue;
            }
            let contents = if a.has(b"Contents") {
                decode_text_string(a.get_deref(b"Contents", &d)?)?
            } else {
                String::new()
            };
            total += contents.len();
            if out.len() >= 8192 || total > 1 << 20 {
                return Err("Komentar melampaui batas".into());
            }
            out.push(Comment {
                page: p,
                index: idx + 1,
                object: id,
                parent: a.get(b"IRT").ok().map(Object::as_reference).transpose()?,
                contents,
                state: a.get(b"State").ok().map(decode_text_string).transpose()?,
            });
        }
    }
    Ok(out)
}
pub fn edit(mut d: Document, r: &Request) -> Result<Vec<u8>> {
    let e = r.entry.as_ref().ok_or("Index required")?;
    let i = e.index.checked_sub(1).ok_or("Index starts at 1")?;
    let pages = d.get_pages();
    let &[n] = r.pages.as_slice() else {
        return Err("Select one page".into());
    };
    let &p = pages.get(&n).ok_or("Page missing")?;
    if r.op.starts_with("layer-") {
        layer(&mut d, i, r.op == "layer-on")?
    } else {
        let mut a = annots(&d, p)?;
        let parent = a.get(i).ok_or("Comment missing")?.as_reference()?;
        let target = d.get_dictionary(parent)?;
        if !markup(target) {
            return Err("Not a markup annotation".into());
        }
        let rect = target.get_deref(b"Rect", &d)?.clone();
        let t = e.name.trim();
        if t.is_empty() || t.len() > 4096 {
            return Err("Comment length".into());
        }
        let mut note = dictionary! {"Type"=>"Annot","Subtype"=>"Text","Rect"=>rect,"P"=>p,"IRT"=>parent,"RT"=>"R","Contents"=>unicode(t),"Name"=>"Comment","F"=>4};
        if r.op == "comment-status" {
            if !["Accepted", "Rejected", "Cancelled", "Completed", "None"].contains(&t) {
                return Err("Unknown review state".into());
            }
            note.set("StateModel", Object::string_literal("Review"));
            note.set("State", Object::string_literal(t));
        }
        a.push(d.add_object(note).into());
        d.get_dictionary_mut(p)?.set("Annots", a);
    }
    serialize(d, pages.len())
}
