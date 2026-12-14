//! MTEXT line positions, as BricsCAD plots them.
#![cfg(feature = "render")]

use acadrust::entities::{LineSpacingStyle, MText};
use acadrust::render::{compile, CompileOptions};
use acadrust::types::Vector3;
use acadrust::{CadDocument, EntityType};

/// The lowest ink of `value` set at height 3 with its top at the origin.
fn low(value: &str, spacing: LineSpacingStyle) -> f64 {
    let mut mtext = MText::with_value(value, Vector3::ZERO).with_height(3.0);
    mtext.line_spacing_style = spacing;
    let mut doc = CadDocument::new();
    doc.add_entity(EntityType::MText(Box::new(mtext))).unwrap();
    let scene = compile(&doc, &CompileOptions::default());
    scene.strokes.iter().flat_map(|s| &s.points).map(|p| p.y).fold(f64::MAX, f64::min)
}

fn assert_low(value: &str, spacing: LineSpacingStyle, expected: f64) {
    let found = low(value, spacing);
    assert!((found - expected).abs() < 0.01, "{value:?}: lowest ink {found}, not {expected}");
}

#[test]
fn single_spacing_is_five_thirds_of_the_text_height() {
    let value = ["E"; 11].join("\\P");
    assert_low(&value, LineSpacingStyle::AtLeast, -53.0);
}

/// "At least" spacing keeps the gap below the line above and then fits the
/// line's tallest ink, so capitals with something higher in them drop further.
#[test]
fn ink_above_the_capitals_pushes_its_line_down() {
    let value = "E\\PE\\P{\\H2x;E}";
    // Baselines at -3, -8 and, for the line twice as tall, -16.
    assert_low(value, LineSpacingStyle::AtLeast, -16.0);
    // With "exactly" spacing nothing in a line moves it.
    assert_low(value, LineSpacingStyle::Exactly, -13.0);
}

/// Arial's "O" stands 1.8% over its capitals. Read off the text frame, which
/// ends on the last baseline.
#[test]
fn an_overshooting_letter_pushes_its_line_down() {
    let mut style = acadrust::tables::TextStyle::new("A");
    style.font_file = "arial.ttf".to_string();
    let mut mtext = MText::with_value("E\\PO\\PE", Vector3::ZERO).with_height(3.0);
    mtext.style = "A".to_string();
    mtext.background_fill_flags = 16;
    mtext.background_scale = 1.0;
    let mut doc = CadDocument::new();
    doc.text_styles.add(style).unwrap();
    doc.add_entity(EntityType::MText(Box::new(mtext))).unwrap();
    let scene = compile(&doc, &CompileOptions::default());
    if !scene.missing_fonts.is_empty() {
        return; // no Arial on this machine
    }
    let frame = scene.strokes.iter().find(|s| s.points.len() == 5).expect("a frame");
    let foot = frame.points.iter().map(|p| p.y).fold(f64::MAX, f64::min);
    assert!((foot + 13.053).abs() < 0.01, "foot of the frame at {foot}");
}
