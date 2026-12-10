//! Conservative page-content editing. Never simulate replacement with an opaque overlay.
use crate::{
    pages::{attr, serialize, Request},
    Result,
};
use lopdf::{content::Content, Dictionary, Document, Object, ObjectId, Stream};
use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Edit {
    #[serde(default)]
    pub original: String,
    pub min: Option<i64>,
    pub max: Option<i64>,
    #[serde(default)]
    pub value: String,
}
fn resources(d: &Document, p: ObjectId) -> Result<Dictionary> {
    let o = attr(d, p, b"Resources")?.ok_or("Missing resources")?;
    Ok(d.dereference(&o)?.1.as_dict()?.clone())
}
fn simple_stream(d: &Document, p: ObjectId) -> Result<Content> {
    let stream = d
        .get_dictionary(p)?
        .get_deref(b"Contents", d)?
        .as_stream()?;
    if stream.dict.has(b"Filter") || stream.content.len() > 256 * 1024 {
        return Err("Only small unfiltered standalone streams supported".into());
    }
    Ok(Content::decode(&stream.content)?)
}
fn write_stream(d: &mut Document, p: ObjectId, ops: Content) -> Result<()> {
    let id = d.add_object(Stream::new(Dictionary::new(), ops.encode()?));
    d.get_dictionary_mut(p)?.set("Contents", id);
    Ok(())
}
fn edit_block(d: &mut Document, p: ObjectId, e: &Edit) -> Result<()> {
    let fallback = "Unsupported block; choose Add Text Box for a separate annotation.";
    if [e.original.as_str(), e.value.as_str()]
        .iter()
        .any(|s| s.is_empty() || s.len() > 512 || !s.bytes().all(|b| (32..127).contains(&b)))
    {
        return Err(fallback.into());
    }
    let mut stream = simple_stream(d, p)?;
    let [bt, tf, td, tj, et] = &mut stream.operations[..] else {
        return Err(fallback.into());
    };
    if (
        bt.operator.as_str(),
        tf.operator.as_str(),
        td.operator.as_str(),
        tj.operator.as_str(),
        et.operator.as_str(),
    ) != ("BT", "Tf", "Td", "Tj", "ET")
        || tf.operands.len() != 2
        || td.operands.len() != 2
        || tj.operands.len() != 1
        || tj.operands[0].as_str()? != e.original.as_bytes()
    {
        return Err(fallback.into());
    }
    let res = resources(d, p)?;
    let fonts = res.get_deref(b"Font", d)?.as_dict()?;
    let font = fonts.get_deref(tf.operands[0].as_name()?, d)?.as_dict()?;
    if font.get(b"Subtype")?.as_name()? != b"Type1"
        || font.get(b"Encoding")?.as_name()? != b"WinAnsiEncoding"
        || !matches!(
            font.get(b"BaseFont")?.as_name()?,
            b"Helvetica" | b"Times-Roman" | b"Courier"
        )
        || font.has(b"ToUnicode")
        || font.has(b"Widths")
        || font.has(b"FontDescriptor")
    {
        return Err(fallback.into());
    }
    tj.operands[0] = Object::string_literal(e.value.as_bytes());
    write_stream(d, p, stream)
}
fn placement(d: &Document, p: ObjectId) -> Result<(Content, Vec<u8>)> {
    let s = simple_stream(d, p)?;
    let [save, cm, draw, restore] = s.operations.as_slice() else {
        return Err("One isolated image required".into());
    };
    if [
        save.operator.as_str(),
        cm.operator.as_str(),
        draw.operator.as_str(),
        restore.operator.as_str(),
    ] != ["q", "cm", "Do", "Q"]
        || cm.operands.len() != 6
        || draw.operands.len() != 1
    {
        return Err("Unsupported image placement".into());
    }
    let m = cm
        .operands
        .iter()
        .map(Object::as_float)
        .collect::<lopdf::Result<Vec<_>>>()?;
    if !m.iter().all(|n| n.is_finite()) || m[0] <= 0. || m[3] <= 0. || m[1] != 0. || m[2] != 0. {
        return Err("Only positive axis-aligned images supported".into());
    }
    let name = draw.operands[0].as_name()?.to_vec();
    let res = resources(d, p)?;
    let im = res
        .get_deref(b"XObject", d)?
        .as_dict()?
        .get_deref(&name, d)?
        .as_stream()?;
    if im.dict.get(b"Subtype")?.as_name()? != b"Image" {
        return Err("Not an image".into());
    }
    Ok((s, name))
}
pub fn image(mut docs: Vec<Document>, r: &Request) -> Result<Vec<u8>> {
    use lopdf::content::Operation;
    if docs.len() != if r.op == "image-replace" { 2 } else { 1 } {
        return Err("Wrong input count".into());
    }
    let mut d = docs.remove(0);
    let pages = d.get_pages();
    let &[n] = r.pages.as_slice() else {
        return Err("Choose one page".into());
    };
    let &p = pages.get(&n).ok_or("Missing page")?;
    let (mut ops, name) = placement(&d, p)?;
    if r.op == "image-replace" {
        let other = &docs[0];
        let pp = other.get_pages();
        if pp.len() != 1 {
            return Err("Replacement must be a single image page".into());
        }
        let p2 = pp[&1];
        let (_, n2) = placement(other, p2)?;
        let res2 = resources(other, p2)?;
        let im = res2
            .get_deref(b"XObject", other)?
            .as_dict()?
            .get_deref(&n2, other)?
            .as_stream()?;
        if im.dict.iter().any(|(k, _)| {
            !matches!(
                k.as_slice(),
                b"Type"
                    | b"Subtype"
                    | b"Length"
                    | b"ColorSpace"
                    | b"Width"
                    | b"Height"
                    | b"BitsPerComponent"
                    | b"Filter"
            )
        }) || !matches!(
            im.dict.get(b"ColorSpace")?.as_name()?,
            b"DeviceRGB" | b"DeviceGray"
        ) || im.dict.get(b"BitsPerComponent")?.as_i64()? != 8
            || im.dict.get(b"Width")?.as_i64()? <= 0
            || im.dict.get(b"Height")?.as_i64()? <= 0
            || (im.dict.has(b"Filter") && im.dict.get(b"Filter")?.as_name()? != b"FlateDecode")
        {
            return Err("Unsupported replacement image".into());
        }
        let mut res = resources(&d, p)?;
        let mut xo = res.get_deref(b"XObject", &d)?.as_dict()?.clone();
        xo.set(
            name,
            d.add_object(Stream::new(im.dict.clone(), im.content.clone())),
        );
        res.set("XObject", xo);
        d.get_dictionary_mut(p)?.set("Resources", res);
    } else {
        let [x, y, rgt, top] = r.rect.ok_or("Missing rectangle")?;
        if ![x, y, rgt, top]
            .iter()
            .all(|v| v.is_finite() && v.abs() < 1e6)
            || rgt <= x
            || top <= y
        {
            return Err("Invalid rectangle".into());
        }
        let (w, h) = (rgt - x, top - y);
        if r.op == "image-place" {
            ops.operations[1].operands = [w, 0., 0., h, x, y].map(Object::from).into();
        } else {
            ops.operations.splice(
                1..1,
                [
                    Operation::new("re", [x, y, w, h].map(Object::from).into()),
                    Operation::new("W", vec![]),
                    Operation::new("n", vec![]),
                ],
            );
        }
        write_stream(&mut d, p, ops)?;
    }
    serialize(d, pages.len())
}
pub fn apply(mut d: Document, r: &Request) -> Result<Vec<u8>> {
    let pages = d.get_pages();
    let &[n] = r.pages.as_slice() else {
        return Err("Choose one page".into());
    };
    let p = *pages.get(&n).ok_or("Page missing")?;
    edit_block(&mut d, p, r.content.as_ref().ok_or("Missing block values")?)?;
    serialize(d, pages.len())
}
