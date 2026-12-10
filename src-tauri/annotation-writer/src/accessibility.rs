use crate::Result;
use lopdf::{decode_text_string, Document};
use serde_json::{json, Value};
/// Structural signals only; presence of tags is not proof of reading order or correct semantics.
pub fn report(d: &Document) -> Result<Value> {
    let cat = d.catalog()?;
    let nonempty = |k: &[u8], dict: &lopdf::Dictionary| {
        dict.get_deref(k, d)
            .ok()
            .and_then(|s| decode_text_string(s).ok())
            .is_some_and(|s| !s.trim().is_empty())
    };
    let mut figures = 0usize;
    let mut missing_alt = 0usize;
    let mut widgets = 0usize;
    let mut without_label = 0usize;
    for o in d.objects.values() {
        let Ok(dict) = o.as_dict() else { continue };
        if dict.get(b"S").and_then(|o| o.as_name()).ok() == Some(b"Figure") {
            figures += 1;
            if !nonempty(b"Alt", dict) {
                missing_alt += 1
            }
        }
        if dict.get(b"Subtype").and_then(|o| o.as_name()).ok() == Some(b"Widget") {
            widgets += 1;
            let parent = dict.get_deref(b"Parent", d).and_then(|v| v.as_dict()).ok();
            if !nonempty(b"TU", dict) && !parent.is_some_and(|p| nonempty(b"TU", p)) {
                without_label += 1
            }
        }
    }
    let marked = cat
        .get_deref(b"MarkInfo", d)
        .and_then(|v| v.as_dict())
        .and_then(|m| m.get(b"Marked"))
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    let title = d
        .trailer
        .get_deref(b"Info", d)
        .and_then(|s| s.as_dict())
        .ok()
        .is_some_and(|i| nonempty(b"Title", i));
    Ok(
        json!({"pages":d.get_pages().len(),"document_language":nonempty(b"Lang",cat),"info_title":title,"marked":marked,"structure_tree":cat.get_deref(b"StructTreeRoot",d).and_then(|s|s.as_dict()).is_ok(),"figure_objects":figures,"figures_without_alt":missing_alt,"widget_objects":widgets,"widgets_without_tooltip":without_label,"pdf_ua_verified":false}),
    )
}
