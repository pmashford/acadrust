//! What [`CompileOptions::as_bricscad`] does to dashes: end dashes take up what is left over, and
//! a curve of more than about 10,000 repeats plots continuous.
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
    let options = CompileOptions {
        as_bricscad: true,
        ..CompileOptions::default()
    };
    compile(&doc, &options).strokes.len()
}

#[test]
fn nine_thousand_repeats_are_still_dashed() {
    assert!(strokes(9_000.0) > 8_000);
}

#[test]
fn eleven_thousand_repeats_are_continuous() {
    assert_eq!(strokes(11_000.0), 1);
}

#[test]
fn dashes_keep_their_length_and_the_end_dashes_take_the_rest() {
    let mut doc = CadDocument::new();
    let mut dashed = LineType::new("LONG");
    dashed.add_element(LineTypeElement::dash(2.0));
    dashed.add_element(LineTypeElement::space(1.0));
    doc.line_types.add(dashed).unwrap();
    let mut line = Line::from_coords(0.0, 0.0, 0.0, 10.0, 0.0, 0.0);
    line.common.linetype = "LONG".to_string();
    doc.add_entity(EntityType::Line(line)).unwrap();
    let options = CompileOptions {
        as_bricscad: true,
        ..CompileOptions::default()
    };
    let lengths: Vec<f64> = compile(&doc, &options)
        .strokes
        .iter()
        .map(|stroke| (stroke.points[1] - stroke.points[0]).length())
        .collect();
    assert_eq!(lengths, [1.5, 2.0, 2.0, 1.5]);
}
