//! A multileader whose content is a block draws the block, at its context's
//! place, scale, turn, normal and colour, with its attributes' own values.
#![cfg(feature = "render")]

use acadrust::entities::multileader::{BlockAttribute, LeaderContentType};
use acadrust::entities::{AttributeDefinition, Circle, EntityType, MultiLeader, Text};
use acadrust::render::{compile, CompileOptions, DisplaySpace, Scene};
use acadrust::tables::{BlockRecord, Layer};
use acadrust::types::{Color, Handle, LineWeight, Vector3};
use acadrust::CadDocument;

/// A block with a circle of radius 5 in the block's colour and an attribute at
/// (-2, 1), and a leader showing it at (30, 20), twice the size and turned a
/// quarter.
fn drawing() -> (CadDocument, MultiLeader) {
    let mut document = CadDocument::new();
    let mut record = BlockRecord::new("BALLOON");
    record.handle = document.allocate_handle();
    record.block_entity_handle = document.allocate_handle();
    record.block_end_handle = document.allocate_handle();
    let block: Handle = record.handle;
    document.block_records.add(record).unwrap();

    let mut circle = Circle::from_center_radius(Vector3::ZERO, 5.0);
    circle.common.owner_handle = block;
    circle.common.color = Color::ByBlock;
    document.add_entity(EntityType::Circle(circle)).unwrap();

    let mut definition = AttributeDefinition::new("NO".into(), "NO".into(), "99".into());
    definition.common.owner_handle = block;
    definition.insertion_point = Vector3::new(-2.0, 1.0, 0.0);
    definition.height = 2.5;
    let definition = document
        .add_entity(EntityType::AttributeDefinition(Box::new(definition)))
        .unwrap();

    let mut leader = MultiLeader::with_text(
        "",
        Vector3::new(20.0, 20.0, 0.0),
        vec![Vector3::ZERO, Vector3::new(15.0, 20.0, 0.0)],
    );
    leader.common.color = Color::Index(5);
    leader.content_type = LeaderContentType::Block;
    leader.block_content_handle = Some(block);
    leader.block_attributes = vec![BlockAttribute {
        attribute_definition_handle: Some(definition),
        index: 1,
        width: 0.0,
        text: "12".into(),
    }];
    let context = &mut leader.context;
    context.has_text_contents = false;
    context.has_block_contents = true;
    context.block_content_handle = Some(block);
    context.block_content_location = Vector3::new(30.0, 20.0, 0.0);
    context.block_content_scale = Vector3::new(2.0, 2.0, 2.0);
    context.block_rotation = std::f64::consts::FRAC_PI_2;
    (document, leader)
}

fn draw((mut document, leader): (CadDocument, MultiLeader)) -> Scene {
    document
        .add_entity(EntityType::MultiLeader(Box::new(leader)))
        .unwrap();
    compile(&document, &CompileOptions::default())
}

/// The colour of the circle of radius 10 about (30, 20).
fn circle(scene: &Scene) -> [u8; 3] {
    scene
        .strokes
        .iter()
        .find(|stroke| {
            stroke.points.len() > 8
                && stroke
                    .points
                    .iter()
                    .all(|p| ((p.x - 30.0).hypot(p.y - 20.0) - 10.0).abs() < 0.1)
        })
        .expect("the block is not drawn")
        .style
        .rgb
}

#[test]
fn the_block_is_drawn_at_its_place_and_scale() {
    assert_eq!(circle(&draw(drawing())), [0, 0, 255]);
}

#[test]
fn the_block_takes_the_content_colour() {
    let (document, mut leader) = drawing();
    leader.context.block_content_color = Color::Index(1);
    assert_eq!(circle(&draw((document, leader))), [255, 0, 0]);
}

#[test]
fn the_block_is_placed_in_the_world_whatever_its_normal() {
    let (document, mut leader) = drawing();
    leader.context.block_content_normal = Vector3::new(0.0, 0.0, -1.0);
    circle(&draw((document, leader)));
}

/// The text is drawn as the strokes a TEXT of the same value would be.
#[test]
fn the_attribute_shows_its_own_value_turned_with_the_block() {
    let mut text = Text::with_value("12", Vector3::new(28.0, 16.0, 0.0));
    text.height = 5.0;
    text.rotation = std::f64::consts::FRAC_PI_2;
    let mut alone = CadDocument::new();
    alone.add_entity(EntityType::Text(Box::new(text))).unwrap();
    let wanted = compile(&alone, &CompileOptions::default()).strokes;
    assert!(!wanted.is_empty());

    let scene = draw(drawing());
    for stroke in &wanted {
        let same = scene.strokes.iter().any(|found| {
            found.points.len() == stroke.points.len()
                && found.points.iter().zip(&stroke.points).all(|(a, b)| (*a - *b).length() < 1e-6)
        });
        assert!(same, "\"12\" is not at its place: {:?}", stroke.points[0]);
    }
}

#[test]
fn a_null_handle_in_the_context_leaves_the_leaders_own() {
    let (document, mut leader) = drawing();
    leader.context.block_content_handle = Some(Handle::NULL);
    circle(&draw((document, leader)));
}

#[test]
fn a_byblock_attribute_takes_the_multileaders_layer() {
    let (mut document, mut leader) = drawing();
    let mut own = Layer::new("LEADERS");
    own.color = Color::Index(3);
    own.line_weight = LineWeight::Value(70);
    document.layers.add(own).unwrap();
    let mut other = Layer::new("NUMBERS");
    other.color = Color::Index(1);
    other.line_weight = LineWeight::Value(20);
    document.layers.add(other).unwrap();
    let definition = leader.block_attributes[0].attribute_definition_handle.unwrap();
    let common = document.get_entity_mut(definition).unwrap().common_mut();
    common.layer = "NUMBERS".to_string();
    common.color = Color::ByBlock;
    common.line_weight = LineWeight::ByBlock;
    leader.common.layer = "LEADERS".to_string();
    leader.common.color = Color::ByLayer;
    leader.common.line_weight = LineWeight::ByLayer;
    document.header.lineweight_display = true;
    document
        .add_entity_to_layout(EntityType::MultiLeader(Box::new(leader)), "Layout1")
        .unwrap();
    let space = DisplaySpace::Layout("Layout1".to_string());
    let scene = compile(&document, &CompileOptions { space, ..CompileOptions::default() });
    let looks: Vec<_> = scene
        .strokes
        .iter()
        .filter(|s| s.style.layer == "NUMBERS")
        .map(|s| (s.style.rgb, s.style.lineweight_mm))
        .collect();
    assert!(!looks.is_empty(), "no attribute");
    assert!(looks.iter().all(|look| *look == ([0, 255, 0], 0.7)), "{looks:?}");
}

#[test]
fn a_null_handle_on_the_leader_leaves_the_contexts() {
    let (document, mut leader) = drawing();
    leader.block_content_handle = Some(Handle::NULL);
    circle(&draw((document, leader)));
}

/// An xref's arrow blocks are named `xref|name` once bound: `_None` still
/// lets the line run to its point.
#[test]
fn a_line_runs_to_the_point_of_an_xrefs_none_arrow() {
    let mut document = CadDocument::new();
    let mut record = BlockRecord::new("XR|_None");
    record.handle = document.allocate_handle();
    let arrow = record.handle;
    document.block_records.add(record).unwrap();
    let mut leader = MultiLeader::with_text(
        "A",
        Vector3::new(20.0, 20.0, 0.0),
        vec![Vector3::ZERO, Vector3::new(15.0, 20.0, 0.0)],
    );
    leader.arrowhead_handle = Some(arrow);
    leader.arrowhead_size = 4.0;
    leader.context.arrowhead_size = 4.0;
    let scene = draw((document, leader));
    let reaches = scene
        .strokes
        .iter()
        .any(|stroke| stroke.points.iter().any(|p| p.length() < 1e-6));
    assert!(reaches, "the line stops short of its point");
}
