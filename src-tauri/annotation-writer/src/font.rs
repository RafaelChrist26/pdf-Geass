//! Single-line Latin FreeText. The AP uses only the selected TrueType glyphs.
use crate::Result;
use lopdf::{dictionary, Dictionary, Document, Object, Stream, StringFormat};
use std::{collections::BTreeMap, fmt::Write};
use subsetter::GlyphRemapper;

const FONT: &[u8] = include_bytes!("../assets/Roboto-Regular.ttf");

pub fn unicode(s: &str) -> Object {
    let mut bytes = vec![0xfe, 0xff];
    for u in s.encode_utf16() {
        bytes.extend(u.to_be_bytes());
    }
    Object::String(bytes, StringFormat::Hexadecimal)
}

pub fn freetext(doc: &mut Document, rect: [f32; 4], s: &str) -> Result<Dictionary> {
    let [x, y, r, t] = rect;
    let (w, h) = (r - x, t - y);
    if !rect.iter().all(|v| v.is_finite()) || w <= 4. || h <= 4. || s.is_empty() || s.len() > 4096 {
        return Err("Kotak teks atau isi tidak valid".into());
    }
    if let Some(c) = s.chars().find(|c| c.is_control() || (*c as u32) > 0x24f) {
        return Err(format!("FreeText tidak mendukung U+{:04X}", c as u32).into());
    }
    let face = embed(doc, s)?;
    let (encoded, advance) = face.encode(s)?;
    let size = 18f32
        .min((h - 4.) / (face.ascent - face.descent))
        .min((w - 4.) * 1000. / advance.max(1) as f32);
    if size < 1. {
        return Err("Kotak teks terlalu kecil untuk isi ini".into());
    }
    let da = format!("/Ig {size:.4} Tf 0.02 0.48 0.31 rg");
    let ap=doc.add_object(Stream::new(dictionary!{"Type"=>"XObject","Subtype"=>"Form","BBox"=>vec![0.into(),0.into(),w.into(),h.into()],
        "Resources"=>dictionary!{"Font"=>dictionary!{"Ig"=>face.id}}},format!("BT {da} 2 {:.4} Td <{encoded}> Tj ET\n",2.-size*face.descent).into_bytes()));
    Ok(
        dictionary! {"Type"=>"Annot","Subtype"=>"FreeText","F"=>4,"Rect"=>rect.iter().copied().map(Object::from).collect::<Vec<_>>(),
        "Contents"=>unicode(s),"DA"=>Object::string_literal(da),"AP"=>dictionary!{"N"=>ap}},
    )
}

pub(crate) struct Face {
    pub id: lopdf::ObjectId,
    pub ascent: f32,
    pub descent: f32,
    widths: Vec<i64>,
    chars: BTreeMap<char, u16>,
}
impl Face {
    pub fn encode(&self, s: &str) -> Result<(String, i64)> {
        let mut hex = String::new();
        let mut advance = 0;
        for c in s.chars() {
            let cid = self.chars.get(&c).ok_or("Glyph tidak tersedia")?;
            write!(hex, "{cid:04X}")?;
            advance += self.widths[*cid as usize]
        }
        Ok((hex, advance))
    }
}

pub(crate) fn embed(doc: &mut Document, s: &str) -> Result<Face> {
    let face = ttf_parser::Face::parse(FONT, 0).map_err(|_| "Font internal rusak")?;
    let units = face.units_per_em() as f32;
    let metric = |v: i16| ((v as f32) * 1000. / units).round() as i64;
    let mut gids = GlyphRemapper::new();
    let mut chars = BTreeMap::new();
    let mut widths = vec![0i64];
    let mut gid_map = vec![0u8, 0];
    for c in s.chars() {
        let unsupported = || format!("FreeText tidak mendukung U+{:04X}", c as u32);
        if c.is_control() || (c as u32) > 0xffff {
            return Err(unsupported().into());
        }
        let gid = face
            .glyph_index(c)
            .filter(|g| g.0 != 0)
            .ok_or_else(unsupported)?;
        let next = chars.len() as u16 + 1;
        chars.entry(c).or_insert_with(|| {
            gid_map.extend(gids.remap(gid.0).to_be_bytes());
            widths.push(
                (face.glyph_hor_advance(gid).unwrap_or(0) as f32 * 1000. / units).round() as i64,
            );
            next
        });
    }
    let subset =
        subsetter::subset(FONT, 0, &gids).map_err(|e| format!("Gagal subset font: {e:?}"))?;
    let mut number = doc.max_id;
    let tag: String = (0..6)
        .map(|_| {
            let ch = (b'A' + (number % 26) as u8) as char;
            number /= 26;
            ch
        })
        .collect();
    let font_name = format!("{tag}+Roboto-Regular");
    let name = Object::Name(font_name.as_bytes().to_vec());
    let bbox = face.global_bounding_box();
    // Carry the upstream license with the redistributed, modified font subset.
    let license = include_str!("../assets/LICENSE-Roboto.txt");
    let xml = format!("<x:xmpmeta xmlns:x='adobe:ns:meta/'><rdf:RDF xmlns:rdf='http://www.w3.org/1999/02/22-rdf-syntax-ns#'><rdf:Description rdf:about='' xmlns:dc='http://purl.org/dc/elements/1.1/'><dc:rights><rdf:Alt><rdf:li xml:lang='x-default'>Copyright 2015 Google Inc. Font subset created by Immergreen PDF. {}</rdf:li></rdf:Alt></dc:rights></rdf:Description></rdf:RDF></x:xmpmeta>",license.replace('&',"&amp;").replace('<',"&lt;").replace('>',"&gt;"));
    let metadata = doc.add_object(Stream::new(
        dictionary! {"Type"=>"Metadata","Subtype"=>"XML"},
        xml.into_bytes(),
    ));
    let stream = doc.add_object(Stream::new(
        dictionary! {"Length1"=>subset.len() as i64,"Metadata"=>metadata},
        subset,
    ));
    let descriptor=doc.add_object(dictionary!{"Type"=>"FontDescriptor","FontName"=>name.clone(),"Flags"=>32,
        "FontBBox"=>vec![metric(bbox.x_min).into(),metric(bbox.y_min).into(),metric(bbox.x_max).into(),metric(bbox.y_max).into()],
        "Ascent"=>metric(face.ascender()),"Descent"=>metric(face.descender()),"CapHeight"=>metric(face.capital_height().unwrap_or(face.ascender())),
        "ItalicAngle"=>0,"StemV"=>80,"FontFile2"=>stream});
    let info = dictionary! {"Registry"=>Object::string_literal("Adobe"),"Ordering"=>Object::string_literal("Identity"),"Supplement"=>0};
    let map = doc.add_object(Stream::new(Dictionary::new(), gid_map));
    let cidfont=doc.add_object(dictionary!{"Type"=>"Font","Subtype"=>"CIDFontType2","BaseFont"=>name.clone(),"CIDSystemInfo"=>info,
        "FontDescriptor"=>descriptor,"CIDToGIDMap"=>map,"W"=>vec![0.into(),Object::Array(widths.iter().copied().map(Object::Integer).collect())]});
    let mut cmap=String::from("/CIDInit /ProcSet findresource begin 12 dict begin begincmap /CIDSystemInfo << /Registry (Adobe) /Ordering (UCS) /Supplement 0 >> def /CMapName /IgUnicode def /CMapType 2 def 1 begincodespacerange <0000> <FFFF> endcodespacerange\n");
    let entries: Vec<_> = chars.iter().map(|(&c, &id)| (c, id)).collect();
    for group in entries.chunks(100) {
        writeln!(cmap, "{} beginbfchar", group.len())?;
        for &(c, cid) in group {
            writeln!(cmap, "<{cid:04X}> <{:04X}>", c as u32)?;
        }
        cmap.push_str("endbfchar\n");
    }
    cmap.push_str("endcmap CMapName currentdict /CMap defineresource pop end end");
    let unicode_map = doc.add_object(Stream::new(Dictionary::new(), cmap.into_bytes()));
    let font = doc.add_object(
        dictionary! {"Type"=>"Font","Subtype"=>"Type0","BaseFont"=>name,"Encoding"=>"Identity-H",
        "DescendantFonts"=>vec![cidfont.into()],"ToUnicode"=>unicode_map},
    );
    Ok(Face {
        id: font,
        ascent: face.ascender() as f32 / units,
        descent: face.descender() as f32 / units,
        widths,
        chars,
    })
}
