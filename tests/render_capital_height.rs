//! TrueType text is sized by the top of the font's A, as BricsCAD sizes it.
#![cfg(feature = "render")]

use acadrust::entities::{AttachmentPoint, EntityType, MText};
use acadrust::render::{compile, CompileOptions};
use acadrust::CadDocument;

/// Where an MTEXT 10 high at 0,0, attached by its top right, starts.
fn start(file: &str, font: Vec<u8>, value: &str) -> f64 {
    let mut doc = CadDocument::new();
    doc.text_styles.get_mut("Standard").unwrap().font_file = file.to_string();
    let mut text = MText::new();
    text.value = value.to_string();
    text.height = 10.0;
    text.attachment_point = AttachmentPoint::TopRight;
    doc.add_entity(EntityType::MText(Box::new(text))).unwrap();
    let options = CompileOptions { font_files: vec![(file.to_string(), font)], ..CompileOptions::default() };
    let scene = compile(&doc, &options);
    assert_eq!(scene.glyphs.len(), 1, "{:?}", scene.skipped);
    scene.glyphs[0].anchor.x
}

/// Widths of right-justified TEXT 10 high, measured in BricsCAD V27. In Times and Cambria the A stands higher than the H.
#[test]
fn words_are_as_wide_as_bricscad_has_them() {
    for (file, width) in [("times.ttf", 106.633), ("arial.ttf", 100.887)] {
        let Ok(font) = std::fs::read(std::path::Path::new("C:/Windows/Fonts").join(file)) else { continue };
        let ours = -start(file, font, "HHHHHHHHHH");
        assert!((ours - width).abs() < 0.01, "{file}: {ours}, BricsCAD {width}");
    }
}

/// The test font has an A, 600 wide and 700 high, and no H.
#[test]
fn a_font_without_an_h_is_sized_by_its_a() {
    let ours = -start("acadrust-test.ttf", include_bytes!("data/acadrust-test.ttf").to_vec(), "A");
    assert!((ours - 10.0 * 600.0 / 700.0).abs() < 0.01, "{ours}");
}
