//! A multileader's lines take the leader's line colour, not the entity's, and
//! its text mask takes the colour it names.
#![cfg(feature = "render")]

use acadrust::entities::{EntityType, MultiLeader};
use acadrust::render::{compile, CompileOptions, Scene};
use acadrust::types::{Color, Vector3};
use acadrust::CadDocument;

const RED: [u8; 3] = [255, 0, 0];
const BLUE: [u8; 3] = [0, 0, 255];

fn scene(change: impl FnOnce(&mut MultiLeader)) -> Scene {
    let mut leader = MultiLeader::with_text(
        "NOTE",
        Vector3::new(20.0, 10.0, 0.0),
        vec![Vector3::new(0.0, 0.0, 0.0), Vector3::new(15.0, 10.0, 0.0)],
    );
    leader.common.color = Color::Index(1);
    leader.line_color = Color::Index(5);
    leader.context.text_color = Color::Index(3);
    change(&mut leader);
    let mut doc = CadDocument::new();
    doc.add_entity(EntityType::MultiLeader(Box::new(leader))).unwrap();
    compile(&doc, &CompileOptions::default())
}

#[test]
fn leader_lines_and_arrow_take_the_line_colour() {
    let scene = scene(|_| {});
    assert!(!scene.strokes.is_empty() && !scene.fills.is_empty());
    // The text is in the stroke font, so it is strokes too: green.
    let green = [0, 255, 0];
    assert!(scene.strokes.iter().all(|s| s.style.rgb != RED), "a stroke kept the entity colour");
    assert!(scene.strokes.iter().any(|s| s.style.rgb == BLUE), "no leader line");
    assert!(scene.strokes.iter().any(|s| s.style.rgb == green), "the text lost its colour");
    assert!(scene.fills.iter().all(|f| f.style.rgb == BLUE), "the arrow kept the entity colour");
}

#[test]
fn a_line_colour_by_block_is_the_entity_colour() {
    let scene = scene(|leader| leader.line_color = Color::ByBlock);
    assert!(scene.strokes.iter().any(|s| s.style.rgb == RED));
    assert!(scene.strokes.iter().all(|s| s.style.rgb != BLUE));
}

/// The two flags as read: 291 (window colour) off, 292 (has a fill) on.
#[test]
fn a_mask_with_its_own_colour_is_that_colour() {
    let scene = scene(|leader| {
        leader.context.background_fill_enabled = false;
        leader.context.background_mask_fill_on = true;
        leader.context.background_fill_color = Color::Index(3);
        leader.context.background_scale_factor = 1.3;
    });
    assert!(
        scene.fills.iter().any(|f| !f.background && f.style.rgb == [0, 255, 0]),
        "no green box behind the text"
    );
}
