//! Where a MTEXT sits against its point: its box runs from the cap top down to
//! the lowest ink, or with "exactly" spacing a third of the text height below
//! the last baseline, whatever the letters. Measured off BricsCAD's plot.
#![cfg(feature = "render")]

use acadrust::entities::{AttachmentPoint, EntityType, LineSpacingStyle, MText};
use acadrust::render::{compile, CompileOptions};
use acadrust::types::Vector3;
use acadrust::CadDocument;

/// The baseline of the leading E of `value`, 10 high, attached at the origin.
fn baseline(value: &str, attach: AttachmentPoint, spacing: LineSpacingStyle) -> f64 {
    let mut mtext = MText::with_value(value, Vector3::ZERO).with_height(10.0);
    mtext.attachment_point = attach;
    mtext.line_spacing_style = spacing;
    let mut doc = CadDocument::new();
    doc.add_entity(EntityType::MText(Box::new(mtext))).unwrap();
    // The E's strokes come first.
    compile(&doc, &CompileOptions::default()).strokes[0]
        .points
        .iter()
        .map(|p| p.y)
        .fold(f64::MAX, f64::min)
}

fn assert_at(found: f64, want: f64) {
    assert!((found - want).abs() < 0.01, "baseline at {found}, not {want}");
}

use AttachmentPoint::{BottomLeft, MiddleLeft, TopLeft};
use LineSpacingStyle::{AtLeast, Exactly};

/// The stroke font's "g" hangs 2.8 below a 10 high line.
#[test]
fn a_descender_counts_at_least_spacing() {
    assert_at(baseline("E", BottomLeft, AtLeast), 0.0);
    assert_at(baseline("Eg", BottomLeft, AtLeast), 2.8);
    assert_at(baseline("E", MiddleLeft, AtLeast), -5.0);
    assert_at(baseline("Eg", MiddleLeft, AtLeast), -3.6);
    assert_at(baseline("Eg", TopLeft, AtLeast), -10.0);
}

#[test]
fn exact_spacing_takes_a_third_below_whatever_the_letters() {
    for value in ["E", "Eg"] {
        assert_at(baseline(value, BottomLeft, Exactly), 10.0 / 3.0);
        assert_at(baseline(value, MiddleLeft, Exactly), -10.0 / 3.0);
        assert_at(baseline(value, TopLeft, Exactly), -10.0);
    }
}
