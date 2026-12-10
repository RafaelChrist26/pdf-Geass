//! Inventory markers, not a certificate that arbitrary content is safe.
use crate::{pages::load, Result};
use lopdf::{Document, Object, ObjectId};
use serde::Serialize;
use std::collections::BTreeSet;

#[derive(Default, Serialize)]
pub struct Inventory {
    info: bool,
    metadata_streams: usize,
    embedded_streams: usize,
    multiple_eof_markers: bool,
}
fn add_stream(doc: &Document, value: &Object, ids: &mut BTreeSet<ObjectId>) -> Result<()> {
    let (id, obj) = doc.dereference(value)?;
    obj.as_stream()?;
    ids.insert(id.ok_or("Expected indirect stream")?);
    Ok(())
}
pub fn inventory(bytes: &[u8]) -> Result<Inventory> {
    let doc = load(bytes)?;
    let (mut metadata, mut embedded) = (BTreeSet::new(), BTreeSet::new());
    // Visit each indirect object once. Walk only direct children; references are
    // already represented in the object table. Never decompress attachment data.
    let mut pending: Vec<_> = doc.objects.values().collect();
    for (&id, obj) in &doc.objects {
        if let Ok(s) = obj.as_stream() {
            match s.dict.get(b"Type").and_then(Object::as_name).ok() {
                Some(b"EmbeddedFile") => {
                    embedded.insert(id);
                }
                Some(b"Metadata") => {
                    metadata.insert(id);
                }
                _ => {}
            }
        }
    }
    while let Some(o) = pending.pop() {
        let d = match o {
            Object::Stream(s) => &s.dict,
            Object::Dictionary(d) => d,
            Object::Array(a) => {
                pending.extend(a);
                continue;
            }
            _ => continue,
        };
        if let Ok(v) = d.get(b"Metadata") {
            add_stream(&doc, v, &mut metadata)?;
        }
        if let Ok(v) = d.get(b"EF") {
            for (_, stream) in doc.dereference(v)?.1.as_dict()?.iter() {
                add_stream(&doc, stream, &mut embedded)?;
            }
        }
        pending.extend(d.iter().map(|(_, v)| v));
    }
    Ok(Inventory {
        info: doc.trailer.has(b"Info"),
        metadata_streams: metadata.len(),
        embedded_streams: embedded.len(),
        multiple_eof_markers: bytes.windows(5).filter(|m| *m == b"%%EOF").take(2).count() > 1,
    })
}
