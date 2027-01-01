//! A MTEXT underline takes the plot style's weight for a colour set inside the
//! note, and the note's own lineweight otherwise.
#![cfg(feature = "render")]

use acadrust::entities::{EntityType, MText};
use acadrust::render::{compile, CompileOptions, Pen};
use acadrust::types::{LineWeight, Vector3};
use acadrust::CadDocument;

const FONT: &[u8] = include_bytes!("data/acadrust-test.ttf");

#[test]
fn each_underline_takes_the_weight_of_its_colour() {
    let mut doc = CadDocument::new();
    doc.header.lineweight_display = true;
    doc.text_styles.get_mut("Standard").unwrap().font_file = "arial.ttf".to_string();
    // The true colour after the index is how a plot style recolours it.
    let value = "\\pxi-2,l2,t2;{\\C1;\\c0;\\LAB}\\P{\\LAB}";
    let mut note = MText::with_value(value, Vector3::ZERO).with_height(3.0);
    note.rectangle_width = 0.0;
    note.common.line_weight = LineWeight::Value(18);
    doc.add_entity(EntityType::MText(Box::new(note))).unwrap();
    let options = CompileOptions {
        font_files: vec![("arial.ttf".to_string(), FONT.to_vec())],
        pens: [(1, 25), (7, 50)].map(|(colour, weight)| (colour, Pen { lineweight: Some(weight), ..Pen::default() })).into_iter().collect(),
        ..CompileOptions::default()
    };
    let weights: Vec<f64> = compile(&doc, &options)
        .strokes
        .iter()
        .map(|stroke| stroke.style.lineweight_mm)
        .collect();
    assert_eq!(weights, [0.25, 0.18]);
}
