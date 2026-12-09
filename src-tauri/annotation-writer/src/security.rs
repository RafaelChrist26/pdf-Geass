use crate::{pages::serialize, Result};
use lopdf::{
    encryption::crypt_filters::{Aes256CryptFilter, CryptFilter},
    Dictionary, Document, EncryptionState, EncryptionVersion, Object, Permissions,
};
use std::{collections::BTreeMap, sync::Arc};

pub fn encrypt(mut doc: Document, pw: &str) -> Result<Vec<u8>> {
    if pw.is_empty() || pw.len() > 127 || pw.contains('\0') {
        return Err("Password perlu 1–127 byte UTF-8 tanpa NUL".into());
    }
    let mut key = [0u8; 32];
    let mut owner = [0u8; 32];
    getrandom::fill(&mut key)
        .and_then(|_| getrandom::fill(&mut owner))
        .map_err(|_| "Entropy OS tidak tersedia")?;
    let owner: String = owner.iter().map(|b| format!("{b:02x}")).collect();
    let filters: BTreeMap<Vec<u8>, Arc<dyn CryptFilter>> = BTreeMap::from([(
        b"StdCF".to_vec(),
        Arc::new(Aes256CryptFilter) as Arc<dyn CryptFilter>,
    )]);
    doc.version = "2.0".into();
    doc.prune_objects();
    let count = doc.get_pages().len();
    let state = EncryptionState::try_from(EncryptionVersion::V5 {
        encrypt_metadata: true,
        crypt_filters: filters,
        file_encryption_key: &key,
        stream_filter: b"StdCF".to_vec(),
        string_filter: b"StdCF".to_vec(),
        owner_password: &owner,
        user_password: pw,
        permissions: Permissions::all(),
    })?;
    doc.encrypt(&state)?;
    let mut out = vec![];
    doc.save_to(&mut out)?;
    let check = Document::load_mem_with_options(&out, lopdf::LoadOptions::with_password(pw))?;
    if check.get_pages().len() != count || Document::load_mem(&out).is_ok_and(|d| !d.is_encrypted())
    {
        return Err("Verifikasi enkripsi gagal".into());
    }
    Ok(out)
}
fn scrub_dict(d: &mut Dictionary) {
    for key in [b"Metadata".as_slice(), b"PieceInfo", b"LastModified"] {
        d.remove(key);
    }
    for (_, v) in d.iter_mut() {
        scrub(v)
    }
}
fn scrub(o: &mut Object) {
    match o {
        Object::Array(a) => a.iter_mut().for_each(scrub),
        Object::Dictionary(d) => scrub_dict(d),
        Object::Stream(s) => scrub_dict(&mut s.dict),
        _ => (),
    }
}
pub fn sanitize(mut doc: Document) -> Result<Vec<u8>> {
    let pages = doc.get_pages().len();
    doc.trailer.remove(b"Info");
    doc.trailer.remove(b"ID");
    scrub_dict(&mut doc.trailer);
    for o in doc.objects.values_mut() {
        scrub(o)
    }
    doc.prune_objects();
    if doc
        .objects
        .values()
        .filter_map(|o| o.as_stream().ok())
        .any(|s| s.dict.get(b"Type").and_then(Object::as_name).ok() == Some(b"Metadata"))
    {
        return Err("Stream metadata masih dirujuk; tidak menerbitkan file".into());
    }
    serialize(doc, pages)
}
