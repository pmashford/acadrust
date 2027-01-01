//! A plot style's pens go by the colour an object ends up with, and where a pen sets no lineweight the object keeps its
//! own. The looks of a block's lines are as BricsCAD V27 plots them.
#![cfg(feature = "render")]

use acadrust::entities::{EntityType, Insert, Line, MText, MultiLeader};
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

/// Layers GREEN (0.40, not what its pen has) and CHILD (white, 0.35), and layer 0 at 0.25.
fn drawing() -> CadDocument {
    let mut doc = CadDocument::new();
    doc.header.lineweight_display = true;
    for (name, colour, weight) in [("GREEN", GREEN, 40), ("CHILD", WHITE, 35)] {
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
    assert_eq!(on(line("GREEN", Color::Index(GREY))), (GREYED, 0.40), "its layer's own weight");
    assert_eq!(on(line("CHILD", Color::Index(GREY))), (GREYED, 0.35), "not the weight of its layer's pen");
    assert_eq!(on(line("CHILD", Color::Rgb { r: 255, g: 0, b: 0 })), ([255, 0, 0], 0.35), "no pen");
}

#[test]
fn a_line_on_layer_0_in_a_block_goes_by_the_inserts_layer() {
    assert_eq!(in_block(line("0", Color::ByLayer), "GREEN", Color::ByLayer), (BLACK, 0.50));
    assert_eq!(in_block(line("0", Color::Index(GREY)), "GREEN", Color::ByLayer), (GREYED, 0.40));
    assert_eq!(in_block(line("0", Color::ByBlock), "0", Color::Index(GREY)), (GREYED, 0.25));
}

#[test]
fn a_byblock_line_goes_by_the_inserts_pen_and_then_its_own_layer() {
    assert_eq!(in_block(line("CHILD", Color::ByBlock), "GREEN", Color::ByLayer), (BLACK, 0.50));
    assert_eq!(in_block(line("CHILD", Color::ByBlock), "GREEN", Color::Index(GREY)), (GREYED, 0.35));
    assert_eq!(in_block(line("CHILD", Color::ByBlock), "0", Color::Index(GREY)), (GREYED, 0.35));
}

#[test]
fn a_pen_with_a_negative_lineweight_sets_none() {
    let mut doc = drawing();
    doc.add_entity(EntityType::Line(line("GREEN", Color::ByLayer))).unwrap();
    let mut options = pens();
    options.pens.insert(GREEN, Pen { color: None, lineweight: Some(-1) });
    assert_eq!(compile(&doc, &options).strokes[0].style.lineweight_mm, 0.40);
}

/// Outside a block there is no insert to take a colour from: it is colour 7, whatever the layer and the line's own
/// lineweight, as BricsCAD V27 plots it.
#[test]
fn a_byblock_colour_outside_a_block_is_colour_7() {
    let mut doc = drawing();
    let mut line = line("GREEN", Color::ByBlock);
    line.common.line_weight = LineWeight::Value(100);
    doc.add_entity(EntityType::Line(line)).unwrap();
    assert_eq!(look(&doc), (BLACK, 0.13));
    let plain = compile(&doc, &CompileOptions::default());
    assert!(plain.strokes[0].style.aci7, "without a plot style too");
}

#[test]
fn a_byblock_line_in_an_insert_with_no_colour_to_give_is_colour_7() {
    for colour in [Color::ByBlock, Color::None] {
        assert_eq!(in_block(line("CHILD", Color::ByBlock), "GREEN", colour), (BLACK, 0.13), "{colour:?}");
        assert_eq!(in_block(line("0", Color::ByLayer), "GREEN", colour), (BLACK, 0.50), "ByLayer goes by the layer: {colour:?}");
    }
}

/// The lineweights of the strokes of a drawing with one more entity, in the order they are drawn, each once in a row.
/// With `font` its words are filled, and only the underlines are strokes.
fn weights(entity: EntityType, font: bool) -> Vec<f64> {
    let mut doc = drawing();
    let mut options = pens();
    if font {
        doc.text_styles.get_mut("Standard").unwrap().font_file = "arial.ttf".to_string();
        options.font_files = vec![("arial.ttf".to_string(), include_bytes!("data/acadrust-test.ttf").to_vec())];
    }
    doc.add_entity(entity).unwrap();
    let mut weights: Vec<f64> = compile(&doc, &options).strokes.iter().map(|s| s.style.lineweight_mm).collect();
    weights.dedup();
    weights
}

/// As measured in BricsCAD V27: an underline is no different from the words above it.
#[test]
fn an_underlined_note_prints_with_the_pens_of_its_words() {
    let note = |value: &str, colour: Color, own: LineWeight| {
        let mut note = MText::with_value(value, Vector3::ZERO).with_height(3.0);
        note.rectangle_width = 0.0;
        (note.common.layer, note.common.color, note.common.line_weight) = ("CHILD".to_string(), colour, own);
        EntityType::MText(Box::new(note))
    };
    for font in [false, true] {
        let red = Color::Index(RED);
        assert_eq!(weights(note("\\LAB", red, LineWeight::ByLayer), font), [0.25], "its own colour, font {font}");
        assert_eq!(weights(note("\\LAB", Color::ByLayer, LineWeight::ByLayer), font), [0.13], "its layer's, font {font}");
        assert_eq!(weights(note("\\LAB", red, LineWeight::Value(100)), font), [0.25], "over its own weight, font {font}");
        assert_eq!(weights(note("\\LAB", Color::Index(GREY), LineWeight::ByLayer), font), [0.35], "a pen with no weight, font {font}");
        assert_eq!(weights(note("{\\LAB}\\P{\\C3;\\LAB}", red, LineWeight::ByLayer), font), [0.25, 0.50], "a colour code, font {font}");
    }
}

/// The lineweights of the line (with its landing) and of the words of a multileader on `layer`.
fn multileader(layer: &str, value: &str, own: Color, line: Color, words: Color, weight: LineWeight) -> (Vec<f64>, Vec<f64>) {
    let weights = |value: &str| -> Vec<f64> {
        let mut doc = drawing();
        let mut leader = MultiLeader::with_text(value, Vector3::new(20.0, 10.0, 0.0), vec![Vector3::ZERO, Vector3::new(15.0, 10.0, 0.0)]);
        (leader.common.layer, leader.common.color, leader.common.line_weight) = (layer.to_string(), own, weight);
        (leader.line_color, leader.context.text_color) = (line, words);
        doc.add_entity(EntityType::MultiLeader(Box::new(leader))).unwrap();
        compile(&doc, &pens()).strokes.iter().map(|s| s.style.lineweight_mm).collect()
    };
    // Without words there is only the line, which is drawn first.
    let mut line = weights("");
    let mut words = weights(value).split_off(line.len());
    line.dedup();
    words.dedup();
    (line, words)
}

/// As measured in BricsCAD V27.
#[test]
fn a_multileaders_words_print_with_the_pen_of_their_colour() {
    let (layer, block, green, red, grey) = (Color::ByLayer, Color::ByBlock, Color::Index(GREEN), Color::Index(RED), Color::Index(GREY));
    for value in ["NOTE", "\\LNOTE"] {
        let look = |on: &str, own: Color, words: Color, weight: LineWeight| multileader(on, value, own, red, words, weight).1;
        assert_eq!(look("CHILD", green, red, LineWeight::ByLayer), [0.25], "{value}");
        assert_eq!(look("CHILD", green, red, LineWeight::Value(100)), [0.25], "{value}: over its own weight");
        assert_eq!(look("CHILD", green, grey, LineWeight::ByLayer), [0.35], "{value}: a pen with no weight");
        // ByLayer is its own colour, but for one that is ByBlock: then, odd as it is, the layer's.
        for (words, own, weight) in [(layer, red, 0.25), (block, red, 0.25), (layer, layer, 0.50), (block, layer, 0.50), (layer, block, 0.50), (block, block, 0.13)] {
            assert_eq!(look("GREEN", own, words, LineWeight::ByLayer), [weight], "{value}: words {words:?} of a {own:?} one");
        }
    }
}

/// As measured in BricsCAD V27: a line that is ByLayer has the multileader's own colour, as one that is ByBlock has.
#[test]
fn a_multileaders_line_prints_with_the_pen_of_its_colour() {
    let (layer, block, red) = (Color::ByLayer, Color::ByBlock, Color::Index(RED));
    for (line, own, weight) in [(red, layer, 0.25), (layer, red, 0.25), (block, red, 0.25), (layer, layer, 0.50), (layer, block, 0.13)] {
        assert_eq!(multileader("GREEN", "NOTE", own, line, Color::Index(WHITE), LineWeight::ByLayer).0, [weight], "a {line:?} line of a {own:?} one");
    }
}
