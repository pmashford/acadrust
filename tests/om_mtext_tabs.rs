//! Tabs and indents are in drawing units until a `\p` code says `x`; from that
//! code on they are in text heights, whether or not later codes repeat it.
#![cfg(feature = "render")]

use acadrust::entities::{EntityType, MText};
use acadrust::render::{compile, CompileOptions};
use acadrust::types::Vector3;
use acadrust::CadDocument;

/// Where the ink of the first and of the last line starts.
fn starts(value: &str) -> (f64, f64) {
    let mtext = MText::with_value(value, Vector3::ZERO).with_height(2.0);
    let mut doc = CadDocument::new();
    doc.add_entity(EntityType::MText(Box::new(mtext))).unwrap();
    let scene = compile(&doc, &CompileOptions::default());
    let points: Vec<Vector3> = scene.strokes.iter().flat_map(|s| s.points.clone()).collect();
    let top = points.iter().map(|p| p.y).fold(f64::MIN, f64::max);
    let bottom = points.iter().map(|p| p.y).fold(f64::MAX, f64::min);
    let left = |near: f64| {
        points
            .iter()
            .filter(|p| (p.y - near).abs() < 1.0)
            .map(|p| p.x)
            .fold(f64::MAX, f64::min)
    };
    (left(top), left(bottom))
}

#[test]
fn a_later_x_code_leaves_earlier_tabs_in_drawing_units() {
    let (first, last) = starts(r"\pt5;^IE\P\P\pxt3;^IE");
    let (alone, _) = starts(r"\pt5;^IE");
    assert!((first - alone).abs() < 1e-6, "first line at {first}, alone at {alone}");
    // 3 text heights of 2 is 6, one unit past the first line's 5.
    assert!((last - first - 1.0).abs() < 1e-6, "{first} then {last}");
}

#[test]
fn a_code_after_an_x_code_is_still_in_text_heights() {
    let (first, last) = starts(r"\pxl3;E\P\P\pl3;E");
    assert!((last - first).abs() < 1e-6, "{first} then {last}");
}
