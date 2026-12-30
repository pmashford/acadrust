//! A leader's arrow is its dimension style's (DIMLDRBLK), with the leader's own
//! override, and its lines take the style's colour (DIMCLRD) and weight
//! (DIMLWD).
#![cfg(feature = "render")]

use acadrust::entities::{EntityType, Leader, Line};
use acadrust::render::{compile, CompileOptions, DisplaySpace, Scene};
use acadrust::tables::{BlockRecord, DimStyle, TableEntry};
use acadrust::types::{Color, Handle, LineWeight, Vector3};
use acadrust::xdata::{ExtendedDataRecord, XDataValue};
use acadrust::CadDocument;

/// A block of one line in the block's colour and weight.
fn block(document: &mut CadDocument, name: &str, from: (f64, f64), to: (f64, f64)) -> Handle {
    let mut record = BlockRecord::new(name);
    record.handle = document.allocate_handle();
    record.block_entity_handle = document.allocate_handle();
    record.block_end_handle = document.allocate_handle();
    let handle = record.handle;
    document.block_records.add(record).unwrap();
    let mut line = Line::from_points(Vector3::new(from.0, from.1, 0.0), Vector3::new(to.0, to.1, 0.0));
    line.common.owner_handle = handle;
    line.common.color = Color::ByBlock;
    line.common.line_weight = LineWeight::ByBlock;
    document.add_entity(EntityType::Line(line)).unwrap();
    handle
}

/// The DSTYLE override of one leader.
fn overrides(values: &[(i16, XDataValue)]) -> ExtendedDataRecord {
    let mut record = ExtendedDataRecord::new("ACAD");
    record.add_value(XDataValue::String("DSTYLE".to_string()));
    record.add_value(XDataValue::ControlString("{".to_string()));
    for (code, value) in values {
        record.add_value(XDataValue::Integer16(*code));
        record.add_value(value.clone());
    }
    record.add_value(XDataValue::ControlString("}".to_string()));
    record
}

/// A leader from (0, 0) to (20, 0) in colour 5, drawn with arrows 6 long.
fn draw(
    mut document: CadDocument,
    change: impl Fn(&mut DimStyle),
    own: &[(i16, XDataValue)],
    as_bricscad: bool,
) -> Scene {
    let mut style = DimStyle::new("L");
    style.set_handle(document.allocate_handle());
    style.dimasz = 3.0;
    style.dimscale = 2.0;
    change(&mut style);
    document.header.lineweight_display = true;
    document.dim_styles.add(style).unwrap();
    let mut leader = Leader::two_point(Vector3::ZERO, Vector3::new(20.0, 0.0, 0.0));
    leader.dimension_style = "L".to_string();
    leader.common.color = Color::Index(5);
    if !own.is_empty() {
        leader.common.extended_data.add_record(overrides(own));
    }
    document
        .add_entity_to_layout(EntityType::Leader(Box::new(leader)), "Layout1")
        .unwrap();
    let space = DisplaySpace::Layout("Layout1".to_string());
    compile(&document, &CompileOptions { space, as_bricscad, ..CompileOptions::default() })
}

fn has_line(scene: &Scene, from: (f64, f64), to: (f64, f64)) -> bool {
    let at = |p: &Vector3, (x, y): (f64, f64)| (p.x - x).hypot(p.y - y) < 1e-6;
    scene.strokes.iter().any(|stroke| {
        stroke.points.windows(2).any(|pair| {
            (at(&pair[0], from) && at(&pair[1], to)) || (at(&pair[0], to) && at(&pair[1], from))
        })
    })
}

fn both(check: impl Fn(bool)) {
    check(false);
    check(true);
}

#[test]
fn the_closed_arrow_is_a_third_of_its_length_across() {
    both(|bricscad| {
        let scene = draw(CadDocument::new(), |_| {}, &[], bricscad);
        let points: Vec<_> = scene.fills.iter().flat_map(|f| f.triangles.iter()).collect();
        let high = points.iter().map(|p| p.y).fold(f64::NEG_INFINITY, f64::max);
        let long = points.iter().map(|p| p.x).fold(f64::NEG_INFINITY, f64::max);
        assert!((long - 6.0).abs() < 1e-6 && (high - 1.0).abs() < 1e-6, "{points:?}");
        assert!(has_line(&scene, (6.0, 0.0), (20.0, 0.0)));
    });
}

#[test]
fn the_styles_arrow_block_is_drawn() {
    both(|bricscad| {
        let mut document = CadDocument::new();
        let arrow = block(&mut document, "_Dot", (-0.5, 0.5), (-1.0, 0.5));
        let scene = draw(document, |s| s.dimldrblk = arrow, &[], bricscad);
        assert!(scene.fills.is_empty(), "a solid arrow as well");
        assert!(has_line(&scene, (3.0, -3.0), (6.0, -3.0)), "no arrow block at the tip");
        assert!(has_line(&scene, (6.0, 0.0), (20.0, 0.0)), "the line does not stop at the arrow");
    });
}

#[test]
fn the_leaders_own_arrow_block_is_drawn() {
    both(|bricscad| {
        let mut document = CadDocument::new();
        let arrow = block(&mut document, "MARK", (-0.5, 0.5), (-1.0, 0.5));
        let scene = draw(document, |_| {}, &[(341, XDataValue::Handle(arrow))], bricscad);
        assert!(has_line(&scene, (3.0, -3.0), (6.0, -3.0)), "no arrow block at the tip");
    });
}

#[test]
fn a_tick_leaves_the_line_whole() {
    both(|bricscad| {
        let mut document = CadDocument::new();
        let tick = block(&mut document, "_Oblique", (-0.5, -0.5), (0.5, 0.5));
        let scene = draw(document, |s| s.dimldrblk = tick, &[], bricscad);
        assert!(has_line(&scene, (0.0, 0.0), (20.0, 0.0)));
        // Turned with the line, which runs towards -X into the tip.
        assert!(has_line(&scene, (3.0, 3.0), (-3.0, -3.0)));
    });
}

#[test]
fn no_arrow_leaves_the_line_whole() {
    both(|bricscad| {
        let mut document = CadDocument::new();
        let none = block(&mut document, "_None", (0.0, 1.0), (1.0, 1.0));
        let scene = draw(document, |s| s.dimldrblk = none, &[], bricscad);
        assert!(scene.fills.is_empty());
        assert!(has_line(&scene, (0.0, 0.0), (20.0, 0.0)));
        assert_eq!(scene.strokes.len(), 1);
    });
}

/// The colour and weight of the line, and the colour of the arrow.
fn looks(scene: &Scene) -> ([u8; 3], f64, [u8; 3]) {
    let line = scene
        .strokes
        .iter()
        .find(|s| s.points.iter().any(|p| (p.x - 20.0).abs() < 1e-6))
        .unwrap();
    (line.style.rgb, line.style.lineweight_mm, scene.fills[0].style.rgb)
}

#[test]
fn the_lines_take_the_styles_colour_and_weight() {
    both(|bricscad| {
        let scene = draw(
            CadDocument::new(),
            |s| {
                s.dimclrd = 1;
                s.dimlwd = 50;
            },
            &[],
            bricscad,
        );
        assert_eq!(looks(&scene), ([255, 0, 0], 0.5, [255, 0, 0]));
    });
}

#[test]
fn the_leaders_own_colour_and_weight_come_first() {
    both(|bricscad| {
        let own = [(176, XDataValue::Integer16(3)), (371, XDataValue::Integer16(100))];
        let scene = draw(CadDocument::new(), |s| s.dimclrd = 1, &own, bricscad);
        assert_eq!(looks(&scene), ([0, 255, 0], 1.0, [0, 255, 0]));
    });
}

#[test]
fn byblock_in_the_style_leaves_the_leaders_colour() {
    both(|bricscad| {
        let scene = draw(CadDocument::new(), |_| {}, &[], bricscad);
        assert_eq!(looks(&scene).0, [0, 0, 255]);
    });
}

#[test]
fn a_style_without_an_arrow_size_draws_no_arrow() {
    both(|bricscad| {
        for size in [0.0, f64::NAN, f64::INFINITY] {
            let scene = draw(CadDocument::new(), |s| s.dimasz = size, &[], bricscad);
            assert!(scene.fills.is_empty(), "an arrow for DIMASZ {size}");
            assert!(has_line(&scene, (0.0, 0.0), (20.0, 0.0)), "the line is cut for DIMASZ {size}");
        }
    });
}

#[test]
fn a_leader_without_a_style_keeps_an_arrow() {
    both(|bricscad| {
        let mut document = CadDocument::new();
        let mut leader = Leader::two_point(Vector3::ZERO, Vector3::new(20.0, 0.0, 0.0));
        leader.dimension_style = "GONE".to_string();
        document.add_entity(EntityType::Leader(Box::new(leader))).unwrap();
        let scene = compile(&document, &CompileOptions { as_bricscad: bricscad, ..CompileOptions::default() });
        assert!(has_line(&scene, (0.18, 0.0), (20.0, 0.0)));
    });
}

/// DIMASZ (41) of the leader's own sizes its hook line.
#[test]
fn the_hook_line_is_as_long_as_the_leaders_own_arrow() {
    let mut document = CadDocument::new();
    let mut style = DimStyle::new("L");
    style.set_handle(document.allocate_handle());
    style.dimasz = 3.0;
    document.dim_styles.add(style).unwrap();
    let mut leader = Leader::two_point(Vector3::ZERO, Vector3::new(20.0, 10.0, 0.0));
    leader.dimension_style = "L".to_string();
    leader.hookline_enabled = true;
    leader.common.extended_data.add_record(overrides(&[(41, XDataValue::Real(5.0))]));
    document.add_entity(EntityType::Leader(Box::new(leader))).unwrap();
    let scene = compile(&document, &CompileOptions { as_bricscad: false, ..CompileOptions::default() });
    assert!(has_line(&scene, (15.0, 10.0), (20.0, 10.0)), "{:?}", scene.strokes);
}
