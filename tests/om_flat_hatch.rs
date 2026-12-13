//! A solid hatch whose boundary encloses no area draws nothing and is not
//! reported as missing.
#![cfg(feature = "render")]

use acadrust::entities::{BoundaryEdge, BoundaryPath, EntityType, Hatch, PolylineEdge};
use acadrust::render::{compile, CompileOptions};
use acadrust::types::Vector2;
use acadrust::CadDocument;

#[test]
fn a_flat_solid_hatch_is_silently_empty() {
    let mut hatch = Hatch::new();
    hatch.is_solid = true;
    let mut path = BoundaryPath::new();
    path.add_edge(BoundaryEdge::Polyline(PolylineEdge::new(
        vec![
            Vector2::new(1000.0, 2000.0),
            Vector2::new(1000.2, 2000.1),
            Vector2::new(1001.0, 2000.5),
        ],
        true,
    )));
    hatch.paths.push(path);
    let mut doc = CadDocument::new();
    doc.add_entity(EntityType::Hatch(Box::new(hatch))).unwrap();
    let scene = compile(&doc, &CompileOptions::default());
    assert!(scene.strokes.is_empty());
    assert!(scene.fills.is_empty());
    assert!(scene.fallbacks.is_empty());
}
