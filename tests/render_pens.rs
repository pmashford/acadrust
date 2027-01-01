//! A plot style's pens go by the colour an object ends up with, and where a pen sets no lineweight the object keeps its
//! own. The looks of a block's lines are as BricsCAD V27 plots them.
#![cfg(feature = "render")]

use acadrust::entities::{EntityType, Insert, Line};
use acadrust::render::{compile, CompileOptions, Pen};
use acadrust::tables::{BlockRecord, Layer};
use acadrust::types::{Color, LineWeight, Vector3};
use acadrust::CadDocument;

const RED: u8 = 1;
const GREEN: u8 = 3;
const WHITE: u8 = 7;
/// Its pen sets no lineweight.
const GREY: u8 = 252;

fn pens() -> CompileOptions {
    let pen = |colour, color, lineweight| (colour, Pen { color, lineweight });
    CompileOptions {
        pens: [pen(RED, None, Some(25)), pen(GREEN, Some([0, 0, 0]), Some(50)), pen(WHITE, Some([0, 0, 0]), Some(13)), pen(GREY, Some([9, 9, 9]), None)]
            .into_iter()
            .collect(),
        ..CompileOptions::default()
    }
}

/// Layers GREEN (0.50) and CHILD (white, 0.35), and layer 0 at 0.25.
fn drawing() -> CadDocument {
    let mut doc = CadDocument::new();
    doc.header.lineweight_display = true;
    for (name, colour, weight) in [("GREEN", GREEN, 50), ("CHILD", WHITE, 35)] {
        let mut layer = Layer::new(name);
        (layer.color, layer.line_weight) = (Color::Index(colour), LineWeight::Value(weight));
        doc.layers.add(layer).unwrap();
    }
    let zero = doc.layers.get_mut("0").unwrap();
    (zero.color, zero.line_weight) = (Color::Index(WHITE), LineWeight::Value(25));
    doc
}

fn line(layer: &str, color: Color) -> Line {
    let mut line = Line::from_points(Vector3::ZERO, Vector3::new(10.0, 0.0, 0.0));
    (line.common.layer, line.common.color) = (layer.to_string(), color);
    line
}

/// The colour and lineweight the one line of a drawing is drawn with.
fn look(doc: &CadDocument) -> ([u8; 3], f64) {
    let scene = compile(doc, &pens());
    let [stroke] = &scene.strokes[..] else { panic!("{} strokes", scene.strokes.len()) };
    (stroke.style.rgb, stroke.style.lineweight_mm)
}

/// A line in a block, the insert on `layer` with `colour`.
fn in_block(mut line: Line, layer: &str, colour: Color) -> ([u8; 3], f64) {
    let mut doc = drawing();
    let mut record = BlockRecord::new("B");
    record.handle = doc.allocate_handle();
    line.common.owner_handle = record.handle;
    doc.block_records.add(record).unwrap();
    doc.add_entity(EntityType::Line(line)).unwrap();
    let mut insert = Insert::new("B", Vector3::ZERO);
    (insert.common.layer, insert.common.color) = (layer.to_string(), colour);
    doc.add_entity(EntityType::Insert(Box::new(insert))).unwrap();
    look(&doc)
}

const BLACK: [u8; 3] = [0, 0, 0];
const GREYED: [u8; 3] = [9, 9, 9];

#[test]
fn a_line_prints_with_the_pen_of_its_colour() {
    let on = |line: Line| {
        let mut doc = drawing();
        doc.add_entity(EntityType::Line(line)).unwrap();
        look(&doc)
    };
    assert_eq!(on(line("GREEN", Color::ByLayer)), (BLACK, 0.50));
    assert_eq!(on(line("GREEN", Color::Index(RED))), ([255, 0, 0], 0.25), "a pen that forces no colour");
    assert_eq!(on(line("GREEN", Color::Index(GREY))), (GREYED, 0.50), "its layer's own weight");
    assert_eq!(on(line("CHILD", Color::Index(GREY))), (GREYED, 0.35), "not the weight of its layer's pen");
    assert_eq!(on(line("CHILD", Color::Rgb { r: 255, g: 0, b: 0 })), ([255, 0, 0], 0.35), "no pen");
}

#[test]
fn a_line_on_layer_0_in_a_block_goes_by_the_inserts_layer() {
    assert_eq!(in_block(line("0", Color::ByLayer), "GREEN", Color::ByLayer), (BLACK, 0.50));
    assert_eq!(in_block(line("0", Color::Index(GREY)), "GREEN", Color::ByLayer), (GREYED, 0.50));
    assert_eq!(in_block(line("0", Color::ByBlock), "0", Color::Index(GREY)), (GREYED, 0.25));
}

#[test]
fn a_byblock_line_goes_by_the_inserts_pen_and_then_its_own_layer() {
    assert_eq!(in_block(line("CHILD", Color::ByBlock), "GREEN", Color::ByLayer), (BLACK, 0.50));
    assert_eq!(in_block(line("CHILD", Color::ByBlock), "GREEN", Color::Index(GREY)), (GREYED, 0.35));
    assert_eq!(in_block(line("CHILD", Color::ByBlock), "0", Color::Index(GREY)), (GREYED, 0.35));
}
