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

/// The test font with its A and B under `first` and the letter after it, and
/// nothing drawn for a letter it does not have.
fn lettered(first: u8) -> Vec<u8> {
    let mut font = include_bytes!("data/acadrust-test.ttf").to_vec();
    let table = |font: &[u8], tag: &[u8]| {
        let record = font[12..].chunks(16).find(|r| &r[..4] == tag).unwrap();
        u32::from_be_bytes(record[8..12].try_into().unwrap()) as usize
    };
    let (cmap, loca) = (table(&font, b"cmap"), table(&font, b"loca"));
    let mut put = |at: usize, value: u16| font[at..at + 2].copy_from_slice(&value.to_be_bytes());
    let first = u16::from(first);
    // The second segment of its only kind of letter table: its end, its start and its shift.
    put(cmap + 2 * 18, first + 1);
    put(cmap + 2 * 22, first);
    put(cmap + 2 * 25, 2u16.wrapping_sub(first));
    // Glyph 0 ends where it starts.
    put(loca, 0x0d);
    font
}

#[test]
fn a_font_without_an_a_is_sized_by_its_h() {
    let ours = -start("letters.ttf", lettered(b'H'), "H");
    assert!((ours - 10.0 * 600.0 / 700.0).abs() < 0.01, "{ours}");
}

/// A font of symbols has neither: it is sized as most fonts are.
#[test]
fn a_font_without_an_a_and_an_h_is_sized_as_is_usual() {
    let ours = -start("symbols.ttf", lettered(b'X'), "X");
    assert!((ours - 10.0 * 600.0 / 716.0).abs() < 0.01, "{ours}");
}
