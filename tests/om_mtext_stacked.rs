//! Where BricsCAD V27 puts the figures of a stacked text and how much room their line gets (33 notes, read off its own fragments). The upper figure
//! stands a third of its height over the top of the lower one, or over the line where there is none (right on the top in a diagonal one). The line makes
//! room for what stands over its own height, whatever the line spacing, and the gap under it gives that room back, up to a third of the line's height.
#![cfg(feature = "render")]

use acadrust::entities::{EntityType, LineSpacingStyle, MText};
use acadrust::render::{compile, CompileOptions};
use acadrust::CadDocument;
use LineSpacingStyle::{AtLeast, Exactly};

/// How far under its point the lines of a note 10 high stand, and the figures 1 and 2, each from the top down. None without the font.
fn stands(font: &str, value: &str, spacing: LineSpacingStyle, factor: f64) -> Option<(Vec<f64>, Vec<f64>)> {
    let file = std::fs::read(format!("C:/Windows/Fonts/{font}")).ok()?;
    let mut doc = CadDocument::new();
    doc.text_styles.get_mut("Standard").unwrap().font_file = font.to_string();
    let mut text = MText::new();
    (text.value, text.height, text.rectangle_width) = (value.to_string(), 10.0, 0.0);
    (text.line_spacing_style, text.line_spacing_factor) = (spacing, factor);
    doc.add_entity(EntityType::MText(Box::new(text))).unwrap();
    let scene = compile(&doc, &CompileOptions { font_files: vec![(font.to_string(), file)], ..CompileOptions::default() });
    let (figures, words): (Vec<_>, Vec<_>) =
        scene.glyphs.iter().filter(|g| !g.text.is_empty()).partition(|g| g.text.chars().all(|c| c.is_ascii_digit()));
    let down = |glyphs: Vec<&acadrust::render::GlyphRun>| {
        let mut all: Vec<f64> = glyphs.iter().map(|g| -g.anchor.y).collect();
        all.sort_by(f64::total_cmp);
        all.dedup_by(|a, b| (*a - *b).abs() < 1e-6);
        all
    };
    Some((down(words), down(figures)))
}

/// A note, its spacing, its three lines, and how far its figures stand over their line.
type Case<'a> = (String, LineSpacingStyle, f64, [f64; 3], &'a [f64]);

/// Every note against BricsCAD's; `on` is the line that holds the figures.
fn check(font: &str, on: usize, cases: &[Case]) {
    let mut wrong = Vec::new();
    for (value, spacing, factor, lines, over) in cases {
        let Some((at, figures)) = stands(font, value, *spacing, *factor) else { return };
        let mut want = lines.to_vec();
        want.sort_by(f64::total_cmp);
        let mut figures_want: Vec<f64> = over.iter().map(|up| lines[on] - up).collect();
        figures_want.sort_by(f64::total_cmp);
        let near = |got: &[f64], want: &[f64]| got.len() == want.len() && got.iter().zip(want).all(|(a, b)| (a - b).abs() < 2e-3);
        if !near(&at, &want) || !near(&figures, &figures_want) {
            wrong.push(format!("{value} x{factor}: {at:.3?} {figures:.3?}, BricsCAD {want:.3?} {figures_want:.3?}"));
        }
    }
    assert!(wrong.is_empty(), "{font}\n{}", wrong.join("\n"));
}

fn small(stack: &str) -> String {
    format!(r"HxH\PHm\H0.7x;\S{stack};\H1.42857x;H\PHxH")
}

fn full(stack: &str) -> String {
    format!(r"HxH\PHm\S{stack};H\PHxH")
}

fn middle(line: &str) -> String {
    format!(r"HxH\P{{{line}}}\PHxH")
}

#[test]
fn stacked_text_stands_where_bricscad_has_it() {
    check("arial.ttf", 1, &[
        (small("2^"), AtLeast, 1.0, [10.0, 26.667, 43.333], &[2.333]),
        (small("^2"), AtLeast, 1.0, [10.0, 26.667, 43.333], &[0.0]),
        (small("1/2"), AtLeast, 1.0, [10.0, 33.057, 46.391], &[9.362, 0.0]),
        (small("1#2"), AtLeast, 1.0, [10.0, 30.724, 44.057], &[7.029, 0.0]),
        (small("1^2"), AtLeast, 1.0, [10.0, 33.057, 46.391], &[9.362, 0.0]),
        (full("2^"), AtLeast, 1.0, [10.0, 30.041, 43.374], &[3.333]),
        (full("^2"), AtLeast, 1.0, [10.0, 30.041, 43.374], &[0.0]),
        (full("1/2"), AtLeast, 1.0, [10.0, 40.082, 53.415], &[13.374, 0.0]),
        (full("1#2"), AtLeast, 1.0, [10.0, 36.749, 50.082], &[10.041, 0.0]),
        (full("1^2"), AtLeast, 1.0, [10.0, 40.082, 53.415], &[13.374, 0.0]),
        (r"HxH\PHxH\PHxH".to_string(), AtLeast, 1.0, [10.0, 26.667, 43.333], &[]),
        (small("2^"), Exactly, 1.0, [10.0, 26.667, 43.333], &[2.333]),
        (small("1/2"), Exactly, 1.0, [10.0, 26.667, 43.333], &[9.362, 0.0]),
    ]);
}

#[test]
fn a_note_that_starts_with_it_moves_down() {
    let first = |stack: &str| format!(r"Hm\H0.7x;\S{stack};\H1.42857x;H\PHxH\PHxH");
    check("arial.ttf", 0, &[
        (first("2^"), AtLeast, 1.0, [10.0, 26.667, 43.333], &[2.333]),
        (first("1/2"), AtLeast, 1.0, [16.391, 29.724, 46.391], &[9.362, 0.0]),
    ]);
}

#[test]
fn the_room_is_the_same_at_every_line_spacing() {
    check("arial.ttf", 1, &[
        (full("1/2"), AtLeast, 0.5, [10.0, 31.749, 31.708], &[13.374, 0.0]),
        (full("1/2"), AtLeast, 2.0, [10.0, 56.749, 96.830], &[13.374, 0.0]),
        (small("1/2"), AtLeast, 2.0, [10.0, 49.724, 82.781], &[9.362, 0.0]),
        (middle("HxH"), AtLeast, 0.5, [10.0, 18.333, 26.667], &[]),
        (middle("HxH"), AtLeast, 2.0, [10.0, 43.333, 76.667], &[]),
    ]);
}

#[test]
fn the_gap_under_it_gives_the_room_back() {
    check("arial.ttf", 1, &[
        (middle(r"Hm\H0.5x;\S1/2;\H2x;H"), AtLeast, 1.0, [10.0, 28.374, 43.333], &[6.687, 0.0]),
        (middle(r"Hm\H0.55x;\S1/2;\H1.81818x;H"), AtLeast, 1.0, [10.0, 29.545, 43.333], &[7.356, 0.0]),
        (middle(r"Hm\H0.75x;\S2^;\H1.33333x;H"), AtLeast, 1.0, [10.0, 26.697, 43.333], &[2.5]),
        (middle(r"Hm\H0.8x;\S2^;\H1.25x;H"), AtLeast, 1.0, [10.0, 27.366, 43.333], &[2.667]),
        (middle(r"\H2x;Hg\H0.5x;\S1/2;H"), AtLeast, 1.0, [10.0, 40.082, 56.667], &[13.374, 0.0]),
        (middle(r"\H2x;Hg"), AtLeast, 1.0, [10.0, 36.667, 56.667], &[]),
        (middle(r"Hm\S1/2;\H2x;H"), AtLeast, 1.0, [10.0, 40.082, 56.667], &[13.374, 0.0]),
    ]);
}

#[test]
fn one_figure_alone_stands_by_the_middle_of_the_bar() {
    check("arial.ttf", 1, &[
        (middle(r"Hm\S2#;H"), AtLeast, 1.0, [10.0, 26.708, 43.333], &[6.687]),
        (middle(r"Hm\S#2;H"), AtLeast, 1.0, [10.0, 26.708, 43.374], &[-1.667]),
        (middle(r"Hm\S2/;H"), AtLeast, 1.0, [10.0, 30.041, 43.374], &[3.333]),
    ]);
    check("ARIALN.TTF", 1, &[(middle(r"Hm\S1/2;H"), AtLeast, 1.0, [10.0, 40.082, 53.415], &[13.374, 0.0])]);
}
