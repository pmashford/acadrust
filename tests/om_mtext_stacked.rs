//! Where BricsCAD V27 puts the figures of a stacked text and how much room their line gets (15 notes, read off its own fragments): the upper figure stands
//! a third of its height over the top of the lower one, or over the line where there is none (right on the top in a diagonal one), and the line makes room
//! only for what stands over its own height.
#![cfg(feature = "render")]

use acadrust::entities::{EntityType, LineSpacingStyle, MText};
use acadrust::render::{compile, CompileOptions};
use acadrust::CadDocument;

/// How far under its point the lines of a note 10 high in Arial stand, and the figures 1 and 2 over their line. None without the font.
fn stands(value: &str, spacing: LineSpacingStyle) -> Option<(Vec<f64>, Vec<f64>)> {
    let font = std::fs::read("C:/Windows/Fonts/arial.ttf").ok()?;
    let mut doc = CadDocument::new();
    doc.text_styles.get_mut("Standard").unwrap().font_file = "arial.ttf".to_string();
    let mut text = MText::new();
    (text.value, text.height, text.line_spacing_style) = (value.to_string(), 10.0, spacing);
    text.rectangle_width = 0.0;
    doc.add_entity(EntityType::MText(Box::new(text))).unwrap();
    let scene = compile(&doc, &CompileOptions { font_files: vec![("arial.ttf".to_string(), font)], ..CompileOptions::default() });
    let (figures, words): (Vec<_>, Vec<_>) = scene.glyphs.iter().filter(|g| !g.text.is_empty()).partition(|g| g.text.chars().all(|c| c.is_ascii_digit()));
    let mut lines: Vec<f64> = words.iter().map(|g| -g.anchor.y).collect();
    lines.sort_by(f64::total_cmp);
    lines.dedup_by(|a, b| (*a - *b).abs() < 1e-6);
    let line = |y: f64| lines.iter().copied().filter(|l| *l + 1e-6 >= y).fold(f64::MAX, f64::min);
    let over = figures.iter().map(|g| line(-g.anchor.y) + g.anchor.y).collect();
    Some((lines, over))
}

fn near(got: &[f64], want: &[f64]) -> bool {
    got.len() == want.len() && got.iter().zip(want).all(|(a, b)| (a - b).abs() < 2e-3)
}

#[test]
fn stacked_text_stands_where_bricscad_has_it() {
    use LineSpacingStyle::{AtLeast, Exactly};
    let small = |stack: &str| format!(r"HxH\PHm\H0.7x;\S{stack};\H1.42857x;H\PHxH");
    let full = |stack: &str| format!(r"HxH\PHm\S{stack};H\PHxH");
    let first = |stack: &str| format!(r"Hm\H0.7x;\S{stack};\H1.42857x;H\PHxH\PHxH");
    let cases: [(String, LineSpacingStyle, [f64; 3], &[f64]); 15] = [
        (small("2^"), AtLeast, [10.0, 26.667, 43.333], &[2.333]),
        (small("^2"), AtLeast, [10.0, 26.667, 43.333], &[0.0]),
        (small("1/2"), AtLeast, [10.0, 33.057, 46.391], &[9.362, 0.0]),
        (small("1#2"), AtLeast, [10.0, 30.724, 44.057], &[7.029, 0.0]),
        (small("1^2"), AtLeast, [10.0, 33.057, 46.391], &[9.362, 0.0]),
        (full("2^"), AtLeast, [10.0, 30.041, 43.374], &[3.333]),
        (full("^2"), AtLeast, [10.0, 30.041, 43.374], &[0.0]),
        (full("1/2"), AtLeast, [10.0, 40.082, 53.415], &[13.374, 0.0]),
        (full("1#2"), AtLeast, [10.0, 36.749, 50.082], &[10.041, 0.0]),
        (full("1^2"), AtLeast, [10.0, 40.082, 53.415], &[13.374, 0.0]),
        (r"HxH\PHxH\PHxH".to_string(), AtLeast, [10.0, 26.667, 43.333], &[]),
        (first("2^"), AtLeast, [10.0, 26.667, 43.333], &[2.333]),
        (first("1/2"), AtLeast, [16.391, 29.724, 46.391], &[9.362, 0.0]),
        (small("2^"), Exactly, [10.0, 26.667, 43.333], &[2.333]),
        (small("1/2"), Exactly, [10.0, 26.667, 43.333], &[9.362, 0.0]),
    ];
    let mut wrong = Vec::new();
    for (value, spacing, lines, figures) in cases {
        let Some((at, over)) = stands(&value, spacing) else { return };
        if !near(&at, &lines) || !near(&over, figures) {
            wrong.push(format!("{value}: {at:.3?} {over:.3?}, BricsCAD {lines:?} {figures:?}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
