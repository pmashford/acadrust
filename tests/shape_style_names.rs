//! Shape-file styles that share a name must all survive a DWG round trip. A host drawing records each
//! xref's shape fonts as `SHAPE|REF`, so two of them are ordinary.

use acadrust::tables::TextStyle;
use acadrust::{CadDocument, DwgReader, DwgWriter};

fn two_shape_styles() -> CadDocument {
    let mut document = CadDocument::new();
    for font in ["first.shx", "second.shx"] {
        let mut style = TextStyle::new("SHAPE|REF");
        style.font_file = font.into();
        style.is_shape_file = true;
        style.handle = document.allocate_handle();
        document.text_styles.add_allow_duplicate(style);
    }
    document
}

fn shape_fonts(document: &CadDocument) -> Vec<String> {
    let mut fonts: Vec<String> = document
        .text_styles
        .iter()
        .filter(|style| style.is_shape_file)
        .map(|style| style.font_file.clone())
        .collect();
    fonts.sort();
    fonts
}

#[test]
fn two_shape_styles_of_one_name_both_survive_a_dwg_round_trip() {
    let bytes = DwgWriter::write_to_vec(&two_shape_styles()).unwrap();
    let read = DwgReader::from_stream(std::io::Cursor::new(bytes)).read().unwrap();
    assert_eq!(shape_fonts(&read), ["first.shx", "second.shx"]);
}
