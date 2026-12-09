//! Redaction writer: accepts dimensions and packed, final opaque RGB only.
use crate::Result;
use lopdf::{dictionary, xref::XrefType, Dictionary, Document, Object, Stream};
use std::io::Read;

pub fn build(mut input: impl Read, archive: bool) -> Result<Vec<u8>> {
    let mut len = [0; 4];
    input.read_exact(&mut len)?;
    let n = u32::from_le_bytes(len) as usize;
    if n > 512 * 1024 {
        return Err("Header pixel terlalu besar".into());
    }
    let mut header = vec![0; n];
    input.read_exact(&mut header)?;
    let pages: Vec<(u32, u32, f32, f32)> = serde_json::from_slice(&header)?;
    if pages.is_empty() || pages.len() > 10000 {
        return Err("Jumlah halaman tidak valid".into());
    }
    let mut d = Document::with_version("1.4");
    d.reference_table.cross_reference_type = XrefType::CrossReferenceTable;
    let tree = d.new_object_id();
    let mut kids = vec![];
    let mut images = vec![];
    let mut total = 0;
    let color = if archive {
        Object::Array(vec!["CalRGB".into(),dictionary!{
            "WhitePoint"=>vec![0.95047.into(),1.into(),1.08883.into()],"Gamma"=>vec![2.2.into(),2.2.into(),2.2.into()],
            "Matrix"=>vec![0.412456.into(),0.212673.into(),0.019334.into(),0.357576.into(),0.715152.into(),0.119192.into(),0.180438.into(),0.072175.into(),0.950304.into()]}.into()])
    } else {
        "DeviceRGB".into()
    };
    for &(w, h, pw, ph) in &pages {
        if w == 0
            || h == 0
            || w > 16384
            || h > 16384
            || !pw.is_finite()
            || !ph.is_finite()
            || pw <= 0.
            || ph <= 0.
            || pw > 8192.
            || ph > 8192.
        {
            return Err("Dimensi pixel tidak valid".into());
        }
        let len = w as usize * h as usize * 3;
        total += len;
        if total > 128 * 1024 * 1024 {
            return Err("RGB melampaui 128 MiB".into());
        }
        let mut rgb = vec![0; len];
        input.read_exact(&mut rgb)?;
        let mut im = Stream::new(
            dictionary! {"Type"=>"XObject","Subtype"=>"Image","Width"=>w as i64,"Height"=>h as i64,"ColorSpace"=>color.clone(),"BitsPerComponent"=>8},
            rgb.clone(),
        );
        im.compress()?;
        let image = d.add_object(im);
        images.push((image, rgb));
        let ops = d.add_object(Stream::new(
            Dictionary::new(),
            format!("q {pw:.6} 0 0 {ph:.6} 0 0 cm /Im Do Q\n").into_bytes(),
        ));
        let page=d.add_object(dictionary!{"Type"=>"Page","Parent"=>tree,"MediaBox"=>vec![0.into(),0.into(),pw.into(),ph.into()],
            "Resources"=>dictionary!{"XObject"=>dictionary!{"Im"=>image}},"Contents"=>ops});
        kids.push(Object::Reference(page));
    }
    if input.read(&mut [0])? != 0 {
        return Err("Data pixel berlebih".into());
    }
    d.objects.insert(
        tree,
        dictionary! {"Type"=>"Pages","Kids"=>kids,"Count"=>pages.len() as i64}.into(),
    );
    let catalog = d.add_object(dictionary! {"Type"=>"Catalog","Pages"=>tree});
    d.trailer.set("Root", catalog);
    if archive {
        let xmp=br#"<?xpacket begin="" id="W5M0MpCehiHzreSzNTczkc9d"?><x:xmpmeta xmlns:x="adobe:ns:meta/"><rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#"><rdf:Description rdf:about="" xmlns:pdfaid="http://www.aiim.org/pdfa/ns/id/"><pdfaid:part>1</pdfaid:part><pdfaid:conformance>B</pdfaid:conformance></rdf:Description></rdf:RDF></x:xmpmeta><?xpacket end="w"?>"#;
        let meta = d.add_object(Stream::new(
            dictionary! {"Type"=>"Metadata","Subtype"=>"XML"},
            xmp.to_vec(),
        ));
        d.catalog_mut()?.set("Metadata", meta);
        let mut id = [0; 16];
        getrandom::fill(&mut id).map_err(|_| "Entropy tidak tersedia")?;
        let id = Object::String(id.to_vec(), lopdf::StringFormat::Hexadecimal);
        d.trailer.set("ID", vec![id.clone(), id]);
    }
    let mut bytes = vec![];
    d.save_to(&mut bytes)?;
    let check = Document::load_mem(&bytes)?;
    if check.objects.len() != 2 + usize::from(archive) + pages.len() * 3
        || check.get_pages().len() != pages.len()
        || check.trailer.has(b"Info")
        || check.trailer.has(b"Prev")
    {
        return Err("Struktur image-only tidak valid".into());
    }
    for (id, expected) in images {
        let s = check.get_object(id)?.as_stream()?;
        let actual = if s.dict.has(b"Filter") {
            s.decompressed_content_with_limit(expected.len())?
        } else {
            s.content.clone()
        };
        if actual != expected {
            return Err("Pixel output berubah".into());
        }
    }
    Ok(bytes)
}
