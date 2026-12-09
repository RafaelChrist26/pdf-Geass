//! Deterministic geometry and glyph specimens, not a user-facing CLI.
use ig_annotation_writer::{append, publish_new, Result};
use lopdf::{dictionary, Dictionary, Document, Object, Stream};
use std::{env, fs, io::Write, path::Path};
fn arr(numbers: &[i64]) -> Object {
    Object::Array(numbers.iter().copied().map(Object::Integer).collect())
}

// Two original stencil glyphs: the FreeText AP has no OS/font dependencies.
fn sample_font(doc: &mut Document) -> lopdf::ObjectId {
    let mut chars = Dictionary::new();
    for (name, program) in [
        ("H", "50 0 100 700 re 450 0 100 700 re 150 300 300 100 re f"),
        (
            "I",
            "100 0 400 100 re 250 100 100 500 re 100 600 400 100 re f",
        ),
    ] {
        chars.set(
            name,
            doc.add_object(Stream::new(
                Dictionary::new(),
                format!("600 0 0 0 600 700 d1 {program}\n").into_bytes(),
            )),
        );
    }
    doc.add_object(dictionary!{"Type"=>"Font","Subtype"=>"Type3","FontBBox"=>arr(&[0,0,600,700]),
      "FontMatrix"=>vec![0.001.into(),0.into(),0.into(),0.001.into(),0.into(),0.into()],
      "FirstChar"=>72,"LastChar"=>73,"Widths"=>arr(&[600,600]),"CharProcs"=>chars,
      "Resources"=>Dictionary::new(),"Encoding"=>dictionary!{"Type"=>"Encoding","Differences"=>vec![72.into(),Object::Name(b"H".to_vec()),Object::Name(b"I".to_vec())]}})
}
fn specimen(doc: &mut Document, kind: &str, x: i64) -> Result<Dictionary> {
    let mut annot = dictionary! {"Type"=>"Annot","Subtype"=>Object::Name(kind.as_bytes().into()),
    "F"=>4,"Rect"=>arr(&[x,210,x+60,240]),"Contents"=>Object::string_literal("HI")};
    let mut resources = Dictionary::new();
    let path=match kind {
        "Line"=>{annot.set("L",arr(&[x+4,214,x+56,236]));"4 4 m 56 26 l S"},
        "Polygon"=>{annot.set("Vertices",arr(&[x+4,214,x+56,214,x+28,236]));"4 4 m 56 4 l 28 26 l h S"},
        "Highlight"|"Underline"|"StrikeOut"=>{
            annot.set("QuadPoints",arr(&[x+4,236,x+56,236,x+4,214,x+56,214]));
            match kind {
                "Highlight"=>{resources.set("ExtGState",dictionary!{"GS"=>dictionary!{"Type"=>"ExtGState","BM"=>"Multiply","ca"=>0.55}});"/GS gs 4 4 52 22 re f"},
                "Underline"=>"4 4 m 56 4 l S", _=>"4 15 m 56 15 l S"
            }
        },
        "Text"=>"4 4 m 23 4 l 30 11 l 30 26 l 4 26 l h S 22 5 m 22 12 l 29 12 l S",
        "FreeText"=>{resources.set("Font",dictionary!{"Ig"=>sample_font(doc)});
                    annot.set("DA",Object::string_literal("/Ig 24 Tf 0.02 0.48 0.31 rg"));"BT /Ig 24 Tf 5 5 Td (HI) Tj ET"},
        "Square"=>"3 3 54 24 re S",
        "Circle"=>"57 15 m 57 21.63 44.91 27 30 27 c 15.09 27 3 21.63 3 15 c 3 8.37 15.09 3 30 3 c 44.91 3 57 8.37 57 15 c h S",
        "Ink"=>{annot.set("InkList",vec![arr(&[x+4,214,x+16,232,x+28,218]),arr(&[x+34,218,x+50,234])]);
            "1 J 1 j 4 4 m 16 22 l 28 8 l S 34 8 m 50 24 l S"},
        _=>return Err("unknown specimen".into())
    };
    let ap=doc.add_object(Stream::new(dictionary!{"Type"=>"XObject","Subtype"=>"Form","BBox"=>arr(&[0,0,60,30]),"Resources"=>resources},
        format!("q 0.02 0.48 0.31 RG 0.02 0.48 0.31 rg 3 w {path} Q\n").into_bytes()));
    annot.set("AP", dictionary! {"N"=>ap});
    Ok(annot)
}
fn main() -> Result<()> {
    let args: Vec<_> = env::args().collect();
    if args.len() != 5 {
        return Err("usage: g2 INPUT OUTPUT SUBTYPE X".into());
    }
    if args[3] == "FreeTextID" {
        let source = fs::read(&args[1])?;
        let candidate = append(&source, 1, |doc| {
            ig_annotation_writer::font::freetext(doc, [12., 210., 188., 240.], &args[4])
        })?;
        return publish_new(Path::new(&args[2]), &source, |f| f.write_all(&candidate));
    }
    let x: i64 = args[4].parse()?;
    if !(0..=140).contains(&x) {
        return Err("specimen outside page".into());
    }
    let source = fs::read(&args[1])?;
    let candidate = append(&source, 1, |doc| specimen(doc, &args[3], x))?;
    publish_new(Path::new(&args[2]), &source, |f| f.write_all(&candidate))
}
