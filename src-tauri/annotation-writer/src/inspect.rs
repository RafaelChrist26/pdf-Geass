//! Inventory markers, not a certificate that arbitrary content is safe.
use crate::{pages::load, Result};
use lopdf::{Document, Object, ObjectId};
use serde::Serialize;
use std::collections::BTreeSet;

#[derive(Default, Serialize)]
pub struct Inventory {
    info: bool,
    info_chars: usize,
    metadata_bytes: usize,
    attachment_bytes: usize,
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
// Read decoded bytes only in memory. Unknown filters/parameters mean
// incomplete inspection, not an empty stream. No filenames are materialized.
fn extracted(doc: &Document, ids: &BTreeSet<ObjectId>, budget: &mut usize) -> Result<usize> {
    use flate2::{Decompress, FlushDecompress, Status};
    let start = *budget;
    for id in ids {
        let s = doc.get_object(*id)?.as_stream()?;
        if !s.dict.has(b"Filter") {
            *budget = budget
                .checked_sub(s.content.len())
                .ok_or("Extraction limit")?;
            continue;
        }
        if s.filters()? != [b"FlateDecode".as_slice()] || s.dict.has(b"DecodeParms") {
            return Err("Unsupported metadata/attachment encoding".into());
        }
        let mut z = Decompress::new(true);
        let mut buf = [0u8; 8192];
        loop {
            let before = (z.total_in(), z.total_out());
            let status = z.decompress(
                &s.content[before.0 as usize..],
                &mut buf,
                FlushDecompress::None,
            )?;
            *budget = budget
                .checked_sub((z.total_out() - before.1) as usize)
                .ok_or("Extraction limit")?;
            if status == Status::StreamEnd && z.total_in() as usize == s.content.len() {
                break;
            }
            if status == Status::StreamEnd || before == (z.total_in(), z.total_out()) {
                return Err("Incomplete compressed stream".into());
            }
        }
    }
    Ok(start - *budget)
}
pub fn inventory(bytes: &[u8]) -> Result<Inventory> {
    let doc = load(bytes)?;
    let (mut metadata, mut embedded) = (BTreeSet::new(), BTreeSet::new());
    // Visit each indirect object once. Walk only direct children; references are
    // already represented in the object table.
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
    let mut info_chars = 0;
    if doc.trailer.has(b"Info") {
        for (_, v) in doc.trailer.get_deref(b"Info", &doc)?.as_dict()?.iter() {
            let v = doc.dereference(v)?.1;
            info_chars += match v {
                Object::String(..) => lopdf::decode_text_string(v)?.chars().count(),
                Object::Name(n) => std::str::from_utf8(n)?.chars().count(),
                _ => return Err("Unsupported Info value".into()),
            };
        }
    }
    let mut budget = 16 << 20;
    Ok(Inventory {
        info_chars,
        metadata_bytes: extracted(&doc, &metadata, &mut budget)?,
        attachment_bytes: extracted(&doc, &embedded, &mut budget)?,
        info: doc.trailer.has(b"Info"),
        metadata_streams: metadata.len(),
        embedded_streams: embedded.len(),
        multiple_eof_markers: bytes.windows(5).filter(|m| *m == b"%%EOF").take(2).count() > 1,
    })
}
