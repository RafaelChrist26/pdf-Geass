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
pub fn apply(mut d: Document, r: &Request) -> Result<Vec<u8>> {
    let pages = d.get_pages();
    let &[n] = r.pages.as_slice() else {
        return Err("Choose one page".into());
    };
    let p = *pages.get(&n).ok_or("Page missing")?;
    edit_block(&mut d, p, r.content.as_ref().ok_or("Missing block values")?)?;
    serialize(d, pages.len())
}
