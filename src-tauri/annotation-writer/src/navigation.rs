use crate::{
    font::unicode,
    pages::{serialize, Request},
    Result,
};
use lopdf::{dictionary, Document, Object, ObjectId};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};

#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    pub index: usize,
    pub name: String,
}

fn label(d: &mut Document, n: u32, name: &str) -> Result<()> {
    let mut pairs = BTreeMap::new();
    if let Ok(root) = d.catalog()?.get(b"PageLabels") {
        let dict = d.dereference(root)?.1.as_dict()?;
        if dict.has(b"Kids") {
            return Err("Label number tree bertingkat belum didukung".into());
        }
        let nums = d.dereference(dict.get(b"Nums")?)?.1.as_array()?;
        if nums.len() % 2 != 0 || nums.len() > 20000 {
            return Err("Label tidak valid".into());
        }
        for v in nums.chunks_exact(2) {
            if pairs.insert(v[0].as_i64()?, v[1].clone()).is_some() {
                return Err("Label ganda".into());
            }
        }
    }
    pairs
        .entry(0)
        .or_insert_with(|| dictionary! {"S"=>"D"}.into());
    pairs.insert(
        i64::from(n - 1),
        dictionary! {"S"=>"D","P"=>unicode(name)}.into(),
    );
    let nums = pairs
        .into_iter()
        .flat_map(|(n, o)| [Object::Integer(n), o])
        .collect::<Vec<_>>();
    d.catalog_mut()?
        .set("PageLabels", dictionary! {"Nums"=>nums});
    Ok(())
}

fn flat(d: &Document, root: ObjectId) -> Result<Vec<ObjectId>> {
    let mut ids = vec![];
    let mut seen = HashSet::new();
    let dict = d.get_dictionary(root)?;
    let mut next = dict
        .get(b"First")
        .ok()
        .map(Object::as_reference)
        .transpose()?;
    while let Some(id) = next {
        let b = d.get_dictionary(id)?;
        if ids.len() >= 10000
            || !seen.insert(id)
            || b.has(b"First")
            || b.has(b"Last")
            || b.get(b"Parent")?.as_reference()? != root
            || b.get(b"Prev").ok().map(Object::as_reference).transpose()? != ids.last().copied()
        {
            return Err("Hanya outline datar yang valid didukung".into());
        }
        ids.push(id);
        next = b.get(b"Next").ok().map(Object::as_reference).transpose()?;
    }
    if ids.last().copied()
        != dict
            .get(b"Last")
            .ok()
            .map(Object::as_reference)
            .transpose()?
    {
        return Err("Rantai outline tidak valid".into());
    }
    Ok(ids)
}
pub fn edit(mut d: Document, r: &Request) -> Result<Vec<u8>> {
    let pages = d.get_pages();
    let &[n] = r.pages.as_slice() else {
        return Err("Pilih satu halaman".into());
    };
    let &page = pages.get(&n).ok_or("Halaman tidak tersedia")?;
    let e = r.entry.as_ref().ok_or("Entri diperlukan")?;
    if e.name.len() > 256 || e.name.chars().any(char::is_control) {
        return Err("Nama tidak valid".into());
    }
    if r.op == "page-label" {
        label(&mut d, n, &e.name)?;
        return serialize(d, pages.len());
    }
    if r.op != "bookmark-delete" && e.name.trim().is_empty() {
        return Err("Judul kosong".into());
    }
    let root = match d.catalog()?.get(b"Outlines") {
        Ok(o) => o.as_reference()?,
        Err(_) if r.op == "bookmark-add" => {
            let id = d.add_object(dictionary! {"Type"=>"Outlines"});
            d.catalog_mut()?.set("Outlines", id);
            id
        }
        _ => return Err("Bookmark tidak ada".into()),
    };
    let mut ids = flat(&d, root)?;
    let dest = vec![Object::Reference(page), Object::Name(b"Fit".to_vec())];
    if r.op == "bookmark-add" {
        ids.push(d.add_object(dictionary! {"Title"=>unicode(&e.name),"Parent"=>root,"Dest"=>dest}));
    } else {
        let i = e
            .index
            .checked_sub(1)
            .filter(|&i| i < ids.len())
            .ok_or("Indeks bookmark tidak valid")?;
        if r.op == "bookmark-edit" {
            let b = d.get_dictionary_mut(ids[i])?;
            if b.has(b"A") {
                return Err("Bookmark dengan action tidak dapat ditarget ulang".into());
            }
            b.set("Title", unicode(&e.name));
            b.set("Dest", dest);
        } else {
            ids.remove(i);
        }
    }
    if ids.is_empty() {
        d.catalog_mut()?.remove(b"Outlines");
    } else {
        let top = d.get_dictionary_mut(root)?;
        top.set("First", ids[0]);
        top.set("Last", *ids.last().unwrap());
        top.set("Count", ids.len() as i64);
        for (i, id) in ids.iter().enumerate() {
            let b = d.get_dictionary_mut(*id)?;
            b.remove(b"Prev");
            b.remove(b"Next");
            if i > 0 {
                b.set("Prev", ids[i - 1]);
            }
            if i + 1 < ids.len() {
                b.set("Next", ids[i + 1]);
            }
        }
    }
    serialize(d, pages.len())
}
