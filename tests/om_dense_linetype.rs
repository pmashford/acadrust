//! A linetype repeating more than about 10,000 times along one curve plots
//! continuous in BricsCAD.
#![cfg(feature = "render")]

use acadrust::entities::{EntityType, Line};
use acadrust::render::{compile, CompileOptions};
use acadrust::tables::linetype::{LineType, LineTypeElement};
use acadrust::CadDocument;

/// Strokes drawn for a line this many repeats of a 1 + 1 dash long.
fn strokes(repeats: f64) -> usize {
    let mut doc = CadDocument::new();
    let mut dashed = LineType::new("EVEN");
    dashed.add_element(LineTypeElement::dash(1.0));
    dashed.add_element(LineTypeElement::space(1.0));
    doc.line_types.add(dashed).unwrap();
    let mut line = Line::from_coords(0.0, 0.0, 0.0, 2.0 * repeats, 0.0, 0.0);
    line.common.linetype = "EVEN".to_string();
    doc.add_entity(EntityType::Line(line)).unwrap();
    compile(&doc, &CompileOptions::default()).strokes.len()
}

#[test]
fn nine_thousand_repeats_are_still_dashed() {
    assert!(strokes(9_000.0) > 8_000);
}

#[test]
fn eleven_thousand_repeats_are_continuous() {
    assert_eq!(strokes(11_000.0), 1);
}
