//! G2 candidate writer. Not invoked by the desktop application.
pub mod accessibility;
pub mod content;
pub mod decorations;
pub mod exchange;
pub mod font;
pub mod forms;
pub mod inspect;
pub mod marks;
pub mod navigation;
pub mod ocr;
pub mod pages;
pub mod review_edit;
pub mod rgb_pdf;
pub mod security;
use lopdf::{Dictionary, Document, IncrementalDocument, Object};
use std::{error::Error, fs, io, path::Path};
use tempfile::NamedTempFile;

pub type Result<T> = std::result::Result<T, Box<dyn Error>>;

/// Add one native annotation, preserving every pre-existing Annots entry.
/// An inherited/shared indirect array is copied, not mutated for other pages.
pub fn append(
    input: &[u8],
    page_number: u32,
    make: impl FnOnce(&mut Document) -> Result<Dictionary>,
) -> Result<Vec<u8>> {
    let mut inc: IncrementalDocument = input.try_into()?;
    let prev = inc.get_prev_documents();
    if prev.is_encrypted() || prev.encryption_state.is_some() || prev.xref_start == 0 {
        return Err("encrypted or repaired input not supported".into());
    }
    let page = *prev.get_pages().get(&page_number).ok_or("missing page")?;
    let page_dict = prev.get_object(page)?.as_dict()?;
    let mut annots = if page_dict.has(b"Annots") {
        prev.dereference(page_dict.get(b"Annots")?)?
            .1
            .as_array()?
            .clone()
    } else {
        Vec::new()
    };
    inc.opt_clone_object_to_new_document(page)?;
    let new = &mut inc.new_document;
    let mut annot = make(new)?;
    annot.set("P", page);
    let id = new.add_object(annot);
    annots.push(Object::Reference(id));
    new.get_object_mut(page)?
        .as_dict_mut()?
        .set("Annots", Object::Array(annots));
    let mut candidate = Vec::new();
    inc.save_to(&mut candidate)?;
    if candidate.len() <= input.len() || !candidate.starts_with(input) {
        return Err("invalid incremental prefix".into());
    }
    Ok(candidate)
}

/// Spike publication boundary: the caller can only write into a new temporary.
pub fn publish_new(
    path: &Path,
    input: &[u8],
    fill: impl FnOnce(&mut fs::File) -> io::Result<()>,
) -> Result<()> {
    let mut tmp = NamedTempFile::new_in(
        path.parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new(".")),
    )?;
    fill(tmp.as_file_mut())?;
    tmp.as_file().sync_all()?;
    let written = fs::read(tmp.path())?;
    if written.len() <= input.len() || !written.starts_with(input) {
        return Err("written prefix mismatch".into());
    }
    let reopened = Document::load_mem(&written)?;
    if reopened.xref_start < input.len() {
        return Err("invalid incremental xref".into());
    }
    tmp.persist_noclobber(path)?;
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    #[test]
    fn partial_write_never_publishes() {
        let root = tempfile::tempdir().unwrap();
        for exists in [false, true] {
            let target = root.path().join("result.pdf");
            if exists {
                fs::write(&target, b"keep").unwrap()
            }
            assert!(publish_new(&target, b"base", |f| {
                f.write_all(b"ba")?;
                Err(io::Error::other("injected write failure"))
            })
            .is_err());
            if exists {
                assert_eq!(fs::read(target).unwrap(), b"keep")
            } else {
                assert!(!target.exists())
            }
        }
    }
}
