//! A layout plots the frame of a raster image only when the drawing's image
//! frame setting is "plotted" (RASTERVARIABLES, IMAGEFRAME = 1). Model space
//! shows the frame either way. An OLE object's frame goes by OLEFRAME, whose
//! default is "displayed but not plotted" (2).
#![cfg(feature = "render")]

use acadrust::entities::{EntityType, Ole2Frame, RasterImage};
use acadrust::objects::{ObjectType, RasterVariables};
use acadrust::render::{compile, CompileOptions, DisplaySpace};
use acadrust::types::Vector3;
use acadrust::CadDocument;

/// The strokes drawn for an image whose frame setting is `mode`, placed on the
/// sheet or in model space.
fn frame_strokes(mode: i16, on_sheet: bool) -> usize {
    let mut doc = CadDocument::new();
    let mut settings = RasterVariables::new();
    settings.handle = doc.allocate_handle();
    settings.display_image_frame = mode;
    doc.objects
        .insert(settings.handle, ObjectType::RasterVariables(settings));
    let image = EntityType::RasterImage(Box::new(RasterImage::new("photo.png", Vector3::ZERO, 64.0, 32.0)));
    let mut options = CompileOptions::default();
    if on_sheet {
        doc.add_entity_to_layout(image, "Layout1").unwrap();
        options.space = DisplaySpace::Layout("Layout1".to_string());
    } else {
        doc.add_entity(image).unwrap();
    }
    compile(&doc, &options).strokes.len()
}

#[test]
fn a_hidden_frame_is_not_plotted() {
    assert_eq!(frame_strokes(0, true), 0);
}

#[test]
fn a_display_only_frame_is_not_plotted() {
    assert_eq!(frame_strokes(2, true), 0);
}

/// Files hold a 3 that IMAGEFRAME cannot be set to. BricsCAD reads it as 2.
#[test]
fn a_setting_that_does_not_exist_plots_no_frame() {
    assert_eq!(frame_strokes(3, true), 0);
    assert_eq!(frame_strokes(3, false), 1);
}

#[test]
fn a_plotted_frame_is_plotted() {
    assert_eq!(frame_strokes(1, true), 1);
}

#[test]
fn model_space_shows_a_display_only_frame() {
    assert_eq!(frame_strokes(2, false), 1);
}

/// The strokes drawn for an OLE object in a drawing whose OLEFRAME is `mode`.
fn ole_strokes(mode: Option<&str>, on_sheet: bool) -> usize {
    let mut doc = CadDocument::new();
    if let Some(mode) = mode {
        doc.set_drawing_variable("OLEFRAME", mode);
    }
    let mut ole = Ole2Frame::new();
    ole.upper_left_corner = Vector3::new(0.0, 32.0, 0.0);
    ole.lower_right_corner = Vector3::new(64.0, 0.0, 0.0);
    let ole = EntityType::Ole2Frame(Box::new(ole));
    let mut options = CompileOptions::default();
    if on_sheet {
        doc.add_entity_to_layout(ole, "Layout1").unwrap();
        options.space = DisplaySpace::Layout("Layout1".to_string());
    } else {
        doc.add_entity(ole).unwrap();
    }
    compile(&doc, &options).strokes.len()
}

#[test]
fn an_ole_frame_is_plotted_only_when_oleframe_says_so() {
    assert_eq!(ole_strokes(None, true), 0);
    assert_eq!(ole_strokes(Some("0"), true), 0);
    assert_eq!(ole_strokes(Some("2"), true), 0);
    assert_eq!(ole_strokes(Some("1"), true), 1);
}

#[test]
fn model_space_hides_an_ole_frame_only_at_0() {
    for shown in [None, Some("1"), Some("2")] {
        assert_eq!(ole_strokes(shown, false), 1);
    }
    assert_eq!(ole_strokes(Some("0"), false), 0);
}
