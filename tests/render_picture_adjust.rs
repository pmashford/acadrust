//! A picture's brightness and contrast as BricsCAD plots them
//! ([`CompileOptions::as_bricscad`]).
#![cfg(feature = "render")]

use acadrust::entities::{EntityType, RasterImage};
use acadrust::render::{compile, CompileOptions};
use acadrust::types::Vector3;
use acadrust::CadDocument;

/// Deletes the file when the test is done with it, passed or not.
struct TempFile(std::path::PathBuf);

impl Drop for TempFile {
    fn drop(&mut self) {
        let _gone: std::io::Result<()> = std::fs::remove_file(&self.0);
    }
}

/// A one row 24 bit BMP of these greys.
fn picture_file(greys: &[u8]) -> TempFile {
    let width = greys.len() as u32;
    let size = 54 + (width * 3).div_ceil(4) * 4;
    let mut bytes = vec![0u8; size as usize];
    bytes[..2].copy_from_slice(b"BM");
    for (at, value) in [(2, size), (10, 54), (14, 40), (18, width), (22, 1)] {
        bytes[at..at + 4].copy_from_slice(&value.to_le_bytes());
    }
    bytes[26] = 1;
    bytes[28] = 24;
    for (pixel, grey) in bytes[54..].as_chunks_mut::<3>().0.iter_mut().zip(greys) {
        pixel.fill(*grey);
    }
    let path = std::env::temp_dir().join(format!(
        "acadrust-adjust-{}-{:?}.bmp",
        std::process::id(),
        std::thread::current().id()
    ));
    std::fs::write(&path, bytes).unwrap();
    TempFile(path)
}

/// The greys drawn for a picture of `greys`.
fn drawn(greys: &[u8], brightness: u8, contrast: u8, options: &CompileOptions) -> Vec<u8> {
    let file = picture_file(greys);
    let mut image =
        RasterImage::new(file.0.to_str().unwrap(), Vector3::ZERO, greys.len() as f64, 1.0);
    image.brightness = brightness;
    image.contrast = contrast;
    let mut document = CadDocument::new();
    document.add_entity(EntityType::RasterImage(Box::new(image))).unwrap();
    let scene = compile(&document, options);
    let pixels = scene.pictures[0].image.pixels().unwrap();
    pixels.as_chunks::<4>().0.iter().map(|pixel| pixel[0]).collect()
}

fn bricscad(greys: &[u8], brightness: u8, contrast: u8) -> Vec<u8> {
    let options = CompileOptions {
        as_bricscad: true,
        ..CompileOptions::default()
    };
    drawn(greys, brightness, contrast, &options)
}

const GREYS: [u8; 7] = [0, 8, 40, 80, 176, 216, 255];

#[test]
fn brightness_above_the_middle_adds() {
    assert_eq!(bricscad(&GREYS, 60, 50), [25, 33, 65, 105, 201, 241, 255]);
}

#[test]
fn brightness_below_the_middle_takes_four_a_point() {
    assert_eq!(bricscad(&GREYS, 40, 50), [0, 0, 0, 40, 136, 176, 215]);
    assert_eq!(bricscad(&GREYS, 20, 50), [0, 0, 0, 0, 56, 96, 135]);
}

#[test]
fn the_ends_of_brightness_are_black_and_white() {
    assert_eq!(bricscad(&GREYS, 0, 50), [0; 7]);
    assert_eq!(bricscad(&GREYS, 100, 50), [255; 7]);
}

#[test]
fn contrast_below_the_middle_moves_towards_grey_and_not_past_it() {
    assert_eq!(bricscad(&[8, 40, 80, 120, 136, 216], 50, 20), [53, 85, 125, 127, 127, 170]);
    assert_eq!(bricscad(&GREYS, 50, 0), [127; 7]);
}

#[test]
fn contrast_above_the_middle_moves_away_from_grey() {
    assert_eq!(bricscad(&[8, 40, 80, 176, 248], 50, 70), [0, 19, 59, 196, 255]);
    assert_eq!(bricscad(&[127, 128], 50, 100), [0, 255]);
}

#[test]
fn brightness_comes_before_contrast() {
    assert_eq!(bricscad(&[6, 124], 60, 30), [51, 128]);
}

#[test]
fn one_store_holds_both_readings() {
    let ours = CompileOptions::default();
    let theirs = CompileOptions {
        as_bricscad: true,
        pictures: std::sync::Arc::clone(&ours.pictures),
        ..CompileOptions::default()
    };
    let file = picture_file(&[80]);
    let mut image = RasterImage::new(file.0.to_str().unwrap(), Vector3::ZERO, 1.0, 1.0);
    image.brightness = 40;
    let mut document = CadDocument::new();
    document.add_entity(EntityType::RasterImage(Box::new(image))).unwrap();
    let first = |options| compile(&document, options).pictures[0].image.pixels().unwrap()[0];
    assert_eq!([first(&ours), first(&theirs)], [55, 40]);
}
