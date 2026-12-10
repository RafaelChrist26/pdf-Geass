//! Page-tree transformations, separate from the incremental annotation writer.
use crate::Result;
use lopdf::{dictionary, Document, Object, ObjectId};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    pub op: String,
    pub pages: Vec<u32>,
    #[serde(default)]
    pub degrees: Option<i64>,
    #[serde(default)]
    pub rect: Option<[f32; 4]>,
    pub sizes: Vec<usize>,
    #[serde(default)]
    pub entry: Option<crate::navigation::Entry>,
    #[serde(default)]
    pub form: Option<crate::forms::FieldEdit>,
    #[serde(default)]
    pub password: Option<String>,
    #[serde(default)]
    pub content: Option<crate::content::Edit>,
}

pub fn load(input: &[u8]) -> Result<Document> {
    if !input.trim_ascii_end().ends_with(b"%%EOF") {
        return Err("PDF terpotong".into());
    }
    let doc = Document::load_mem(input)?;
    if doc.is_encrypted()
        || doc.encryption_state.is_some()
        || doc.xref_start == 0
        || doc.catalog()?.has(b"Perms")
        || doc
            .objects
            .values()
            .filter_map(|o| o.as_dict().ok())
            .any(|d| {
                d.has(b"ByteRange") || d.get(b"FT").and_then(Object::as_name).ok() == Some(b"Sig")
            })
    {
        return Err("PDF rusak, terenkripsi atau bertanda tangan ditolak".into());
    }
    Ok(doc)
}

pub(crate) fn attr(doc: &Document, mut id: ObjectId, key: &[u8]) -> Result<Option<Object>> {
    let mut path = HashSet::new();
    while path.insert(id) && path.len() <= 256 {
        let d = doc.get_object(id)?.as_dict()?;
        if let Ok(o) = d.get(key) {
            return Ok(Some(o.clone()));
        }
        if !d.has(b"Parent") {
            return Ok(None);
        }
        id = d.get(b"Parent")?.as_reference()?;
    }
    Err("Page tree tidak valid".into())
}
pub(crate) fn bounds(doc: &Document, o: Object) -> Result<[f32; 4]> {
    let a = doc.dereference(&o)?.1.as_array()?;
    if a.len() != 4 {
        return Err("Page box tidak valid".into());
    }
    let n = |i: usize| -> Result<f32> { Ok(doc.dereference(&a[i])?.1.as_float()?) };
    Ok([n(0)?, n(1)?, n(2)?, n(3)?])
}
pub fn serialize(mut doc: Document, expected: usize) -> Result<Vec<u8>> {
    doc.prune_objects();
    let mut out = vec![];
    doc.save_to(&mut out)?;
    if load(&out)?.get_pages().len() != expected {
        return Err("Gagal membuka ulang page tree".into());
    }
    Ok(out)
}

pub fn transform(request: &Request, inputs: Vec<Document>) -> Result<Vec<u8>> {
    if matches!(
        request.op.as_str(),
        "bookmark-add" | "bookmark-edit" | "bookmark-delete" | "page-label"
    ) {
        let [doc]: [Document; 1] = inputs.try_into().map_err(|_| "Pilih satu PDF")?;
        return crate::navigation::edit(doc, request);
    }
    if matches!(
        request.op.as_str(),
        "layer-on" | "layer-off" | "comment-reply" | "comment-status"
    ) {
        let [doc]: [Document; 1] = inputs.try_into().map_err(|_| "Pilih satu PDF")?;
        return crate::review_edit::edit(doc, request);
    }
    if request.op == "compress" {
        if inputs.len() != 1 || request.sizes.len() != 1 || !request.pages.is_empty() {
            return Err("Kompresi memerlukan satu dokumen lengkap".into());
        }
        let mut doc = inputs.into_iter().next().unwrap();
        let count = doc.get_pages().len();
        doc.compress();
        let bytes = serialize(doc, count)?;
        if bytes.len() >= request.sizes[0] {
            return Err("Salinan tidak lebih kecil; tidak ada file diterbitkan".into());
        }
        return Ok(bytes);
    }
    if matches!(request.op.as_str(), "encrypt" | "sanitize") {
        if inputs.len() != 1 {
            return Err("Pilih satu dokumen".into());
        }
        let d = inputs.into_iter().next().unwrap();
        return if request.op == "encrypt" {
            crate::security::encrypt(d, request.password.as_deref().ok_or("Password diperlukan")?)
        } else {
            crate::security::sanitize(d)
        };
    }
    if matches!(
        request.op.as_str(),
        "create" | "fill" | "flatten" | "calculate"
    ) {
        if inputs.len() != 1 {
            return Err("Pilih satu PDF".into());
        }
        return crate::forms::apply(inputs.into_iter().next().unwrap(), request);
    }
    if matches!(
        request.op.as_str(),
        "image-replace" | "image-crop" | "image-place"
    ) {
        return crate::content::image(inputs, request);
    }
    if request.op == "edit-block" {
        let [doc]: [Document; 1] = inputs.try_into().map_err(|_| "Choose one PDF")?;
        return crate::content::apply(doc, request);
    }
    if matches!(
        request.op.as_str(),
        "header" | "footer" | "watermark" | "bates" | "background" | "stamp"
    ) {
        let [doc]: [Document; 1] = inputs.try_into().map_err(|_| "Choose one PDF")?;
        return crate::decorations::apply(doc, request);
    }
    let merge = request.op == "merge";
    if inputs.is_empty()
        || inputs.len() > 16
        || (!merge && inputs.len() != 1)
        || (merge && inputs.len() < 2)
    {
        return Err("Jumlah dokumen tidak sesuai".into());
    }
    let mut docs = inputs.into_iter();
    let mut doc = docs.next().unwrap();
    let mut all: Vec<_> = doc.page_iter().collect();
    let safe_tree = |d: &Document| -> Result<()> {
        // A removed page must not survive through an outline, destination, field or link.
        // Do not silently discard structures until their remapping is implemented.
        for key in [
            b"Outlines".as_slice(),
            b"Names",
            b"Dests",
            b"AcroForm",
            b"StructTreeRoot",
            b"PageLabels",
            b"OpenAction",
            b"Threads",
            b"OCProperties",
        ] {
            if d.catalog()?.has(key) {
                return Err(
                    "Navigasi, layer atau form perlu pemetaan; operasi halaman ditolak".into(),
                );
            }
        }
        for id in d.page_iter() {
            for a in d.get_page_annotations(id)? {
                if a.has(b"Dest") || a.has(b"A") || a.has(b"AA") {
                    return Err("Tautan halaman perlu pemetaan".into());
                }
            }
        }
        Ok(())
    };
    if !matches!(request.op.as_str(), "rotate" | "crop") {
        safe_tree(&doc)?;
    }
    for mut other in docs {
        safe_tree(&other)?;
        other.renumber_objects_with(doc.max_id.checked_add(1).ok_or("ID melampaui batas")?);
        all.extend(other.page_iter());
        doc.max_id = other.max_id;
        doc.objects.append(&mut other.objects);
    }
    let total = all.len();
    if total == 0 || total > 10000 {
        return Err("Batas 1–10000 halaman".into());
    }
    let mut selected = HashSet::new();
    for &n in &request.pages {
        if n == 0 || n as usize > total || !selected.insert(n as usize - 1) {
            return Err("Nomor halaman tidak valid atau berulang".into());
        }
    }
    if selected.is_empty() != merge {
        return Err("Seleksi halaman tidak sesuai".into());
    }
    if request.op == "rotate" || request.op == "crop" {
        for &i in &selected {
            let id = all[i];
            if request.op == "rotate" {
                let delta = request.degrees.ok_or("Sudut diperlukan")?;
                if ![-270, -180, -90, 90, 180, 270].contains(&delta) {
                    return Err("Rotasi harus kelipatan 90 derajat".into());
                }
                let old = attr(&doc, id, b"Rotate")?
                    .map(|o| doc.dereference(&o).and_then(|(_, n)| n.as_i64()))
                    .transpose()?
                    .unwrap_or(0);
                if old % 90 != 0 {
                    return Err("Rotasi sumber tidak valid".into());
                }
                doc.get_object_mut(id)?
                    .as_dict_mut()?
                    .set("Rotate", (old.rem_euclid(360) + delta).rem_euclid(360));
            } else {
                let r = request.rect.ok_or("CropBox diperlukan")?;
                let media = bounds(
                    &doc,
                    attr(&doc, id, b"MediaBox")?.ok_or("Tidak ada MediaBox")?,
                )?;
                if !r.iter().all(|f| f.is_finite())
                    || r[0] >= r[2]
                    || r[1] >= r[3]
                    || r[0] < media[0]
                    || r[1] < media[1]
                    || r[2] > media[2]
                    || r[3] > media[3]
                {
                    return Err("CropBox harus di dalam MediaBox".into());
                }
                doc.get_object_mut(id)?.as_dict_mut()?.set(
                    "CropBox",
                    r.into_iter().map(Object::from).collect::<Vec<_>>(),
                );
            }
        }
        return serialize(doc, total);
    }
    let ids: Vec<_> = match request.op.as_str() {
        "merge" => all,
        "delete" => all
            .into_iter()
            .enumerate()
            .filter_map(|(i, id)| (!selected.contains(&i)).then_some(id))
            .collect(),
        "extract" | "reorder" => {
            if request.op == "reorder" && selected.len() != total {
                return Err("Reorder harus menyertakan semua halaman".into());
            }
            request.pages.iter().map(|&n| all[n as usize - 1]).collect()
        }
        _ => return Err("Operasi tidak dikenal".into()),
    };
    if ids.is_empty() {
        return Err("Dokumen tidak boleh kosong".into());
    }
    let root=doc.add_object(dictionary!{"Type"=>"Pages","Count"=>ids.len() as i64,"Kids"=>ids.iter().map(|id|Object::Reference(*id)).collect::<Vec<_>>()});
    for &id in &ids {
        for k in [b"Resources".as_slice(), b"MediaBox", b"CropBox", b"Rotate"] {
            if let Some(o) = attr(&doc, id, k)? {
                doc.get_object_mut(id)?.as_dict_mut()?.set(k, o)
            }
        }
        doc.get_object_mut(id)?.as_dict_mut()?.set("Parent", root)
    }
    doc.catalog_mut()?.set("Pages", root);
    serialize(doc, ids.len())
}
