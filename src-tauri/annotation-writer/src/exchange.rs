//! Explicit exchange of flat, single-valued fields only. Never follow FDF filenames/actions.
use crate::{
    font::unicode,
    forms::{fill, FieldEdit},
    pages::serialize,
    Result,
};
use lopdf::{decode_text_string, dictionary, Document, Object, ObjectId};
use std::collections::{BTreeMap, BTreeSet};
fn fields(d: &Document) -> Result<BTreeMap<String, ObjectId>> {
    let form = d.catalog()?.get_deref(b"AcroForm", d)?.as_dict()?;
    if form.has(b"XFA") || form.has(b"CO") {
        return Err("Active form unsupported".into());
    }
    let a = form.get_deref(b"Fields", d)?.as_array()?;
    if a.len() > 256 {
        return Err("Field limit 256".into());
    }
    let mut out = BTreeMap::new();
    for o in a {
        let id = o.as_reference()?;
        let f = d.get_dictionary(id)?;
        let name = decode_text_string(f.get(b"T")?)?;
        if f.has(b"AA")
            || f.has(b"A")
            || !matches!(f.get(b"FT")?.as_name()?, b"Tx" | b"Btn" | b"Ch")
            || (f.has(b"Ff") && f.get(b"Ff")?.as_i64()? & (1 << 13) != 0)
            || out.insert(name, id).is_some()
        {
            return Err("Active, password or ambiguous field".into());
        }
    }
    Ok(out)
}
fn value(v: &Object) -> Result<String> {
    Ok(match v {
        Object::Name(n) => String::from_utf8(n.clone())?,
        Object::String(..) => decode_text_string(v)?,
        _ => return Err("Simple value required".into()),
    })
}
fn safe(s: &str) -> bool {
    !s.chars().any(char::is_control)
        && !s
            .trim_start()
            .starts_with(['=', '+', '-', '@', '＝', '＋', '－', '＠'])
}
fn quote(s: &str) -> String {
    format!("\"{}\"", s.replace('"', "\"\""))
}
pub fn export(d: &Document, fmt: &str) -> Result<Vec<u8>> {
    let mut csv = String::from("field,value\r\n");
    let mut arr = vec![];
    for (name, id) in fields(d)? {
        let f = d.get_dictionary(id)?;
        let v = if f.has(b"V") {
            f.get_deref(b"V", d)?.clone()
        } else {
            unicode("")
        };
        let s = value(&v)?;
        if fmt == "csv" {
            if !safe(&name) || !safe(&s) {
                return Err("Unsafe spreadsheet cell".into());
            }
            csv.push_str(&format!("{},{}\r\n", quote(&name), quote(&s)));
        } else {
            arr.push(Object::Dictionary(dictionary! {"T"=>unicode(&name),"V"=>v}));
        }
    }
    if fmt == "csv" {
        return Ok(csv.into_bytes());
    }
    let mut f = Document::with_version("1.2");
    let root = f.add_object(dictionary! {"FDF"=>dictionary!{"Fields"=>arr}});
    f.trailer.set("Root", root);
    let mut bytes = vec![];
    f.save_to(&mut bytes)?;
    bytes[..4].copy_from_slice(b"%FDF");
    Ok(bytes)
}
fn csv_pair(s: &str) -> Result<(String, String)> {
    let mut it = s.chars().peekable();
    let mut row = vec![];
    loop {
        let mut v = String::new();
        if it.peek() == Some(&'"') {
            it.next();
            loop {
                match it.next() {
                    None => return Err("Unclosed quote".into()),
                    Some('"') if it.peek() == Some(&'"') => {
                        it.next();
                        v.push('"');
                    }
                    Some('"') => break,
                    Some(c) => v.push(c),
                }
            }
        } else {
            while it.peek().is_some_and(|c| *c != ',') {
                let c = it.next().unwrap();
                if c == '"' {
                    return Err("Bad quote".into());
                }
                v.push(c)
            }
        }
        row.push(v);
        if it.peek().is_none() {
            break;
        }
        if it.next() != Some(',') || row.len() >= 2 {
            return Err("Two columns required".into());
        }
    }
    let [a, b]: [String; 2] = row.try_into().map_err(|_| "Two columns required")?;
    Ok((a, b))
}
pub fn import(mut d: Document, mut input: Vec<u8>, fmt: &str) -> Result<Vec<u8>> {
    if input.len() > 1 << 20 {
        return Err("Field data limit 1 MiB".into());
    }
    let mut updates = vec![];
    if fmt == "csv" {
        let mut lines = std::str::from_utf8(&input)?.lines();
        if lines.next() != Some("field,value") {
            return Err("Use header field,value".into());
        }
        for line in lines {
            if updates.len() >= 256 {
                return Err("Too many rows".into());
            }
            updates.push(csv_pair(line)?)
        }
    } else {
        if !input.starts_with(b"%FDF-") || !input.trim_ascii_end().ends_with(b"%%EOF") {
            return Err("FDF required".into());
        }
        input[..4].copy_from_slice(b"%PDF");
        let f = Document::load_mem(&input)?;
        if f.is_encrypted() {
            return Err("Encrypted FDF".into());
        }
        let fd = f.catalog()?.get_deref(b"FDF", &f)?.as_dict()?;
        if fd.iter().any(|(k, _)| k != b"Fields") {
            return Err("Only field data accepted".into());
        }
        let a = fd.get_deref(b"Fields", &f)?.as_array()?;
        if a.len() > 256 {
            return Err("Too many fields".into());
        }
        for o in a {
            let p = f.dereference(o)?.1.as_dict()?;
            if p.len() != 2 {
                return Err("Only flat T/V accepted".into());
            }
            updates.push((decode_text_string(p.get(b"T")?)?, value(p.get(b"V")?)?));
        }
    }
    let ids = fields(&d)?;
    let mut seen = BTreeSet::new();
    if updates.is_empty() {
        return Err("No fields".into());
    }
    for (name, v) in updates {
        if !seen.insert(name.clone()) || v.len() > 4096 {
            return Err("Repeated or oversized field".into());
        }
        let id = *ids.get(&name).ok_or("Unknown field")?;
        fill(
            &mut d,
            id,
            &FieldEdit {
                name,
                value: v,
                kind: String::new(),
                choices: vec![],
            },
        )?;
    }
    let n = d.get_pages().len();
    serialize(d, n)
}
