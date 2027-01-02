//! Where BricsCAD V27 puts the figures of a stacked text and how much room their line gets (some 90 notes, read off its own fragments). The upper figure
//! stands a third of its height over the top of the lower one, or over the line where there is none (right on the top in a diagonal one). The line makes
//! room for what stands over its own height, whatever the line spacing, and the gap under it gives that room back, up to a third of the line's height.
#![cfg(feature = "render")]

use acadrust::entities::{EntityType, LineSpacingStyle, MText};
use acadrust::render::{compile, CompileOptions, GlyphRun};
use acadrust::CadDocument;
use LineSpacingStyle::{AtLeast, Exactly};

/// The texts of a note 10 high, as drawn. None without the font.
fn drawn(font: &str, value: &str, spacing: LineSpacingStyle, factor: f64, width: f64) -> Option<Vec<GlyphRun>> {
    let file = std::fs::read(format!("C:/Windows/Fonts/{font}")).ok()?;
    let mut doc = CadDocument::new();
    doc.text_styles.get_mut("Standard").unwrap().font_file = font.to_string();
    let mut text = MText::new();
    (text.value, text.height, text.rectangle_width) = (value.to_string(), 10.0, width);
    (text.line_spacing_style, text.line_spacing_factor) = (spacing, factor);
    doc.add_entity(EntityType::MText(Box::new(text))).unwrap();
    let scene = compile(&doc, &CompileOptions { font_files: vec![(font.to_string(), file)], ..CompileOptions::default() });
    Some(scene.glyphs.into_iter().filter(|g| !g.text.is_empty()).collect())
}

/// How far under their note's point these stand, each height once, from the top down.
fn down<'a>(glyphs: impl Iterator<Item = &'a GlyphRun>) -> Vec<f64> {
    let mut all: Vec<f64> = glyphs.map(|g| -g.anchor.y).collect();
    all.sort_by(f64::total_cmp);
    all.dedup_by(|a, b| (*a - *b).abs() < 1e-6);
    all
}

fn figure(g: &GlyphRun) -> bool {
    g.text.chars().all(|c| c.is_ascii_digit())
}

fn near(got: &[f64], want: &[f64]) -> bool {
    got.len() == want.len() && got.iter().zip(want).all(|(a, b)| (a - b).abs() < 2e-3)
}

/// A note, its spacing, its three lines, and how far its figures stand over their line.
type Case<'a> = (String, LineSpacingStyle, f64, [f64; 3], &'a [f64]);

/// Every note against BricsCAD's; `on` is the line that holds the figures.
fn check(font: &str, on: usize, cases: &[Case<'_>]) {
    let mut wrong = Vec::new();
    for (value, spacing, factor, lines, over) in cases {
        let Some(glyphs) = drawn(font, value, *spacing, *factor, 0.0) else { return };
        let (at, figures) = (down(glyphs.iter().filter(|g| !figure(g))), down(glyphs.iter().filter(|g| figure(g))));
        let mut want = lines.to_vec();
        want.sort_by(f64::total_cmp);
        let mut figures_want: Vec<f64> = over.iter().map(|up| lines[on] - up).collect();
        figures_want.sort_by(f64::total_cmp);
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

/// A line with a stack of `size` in it, under `\A` of `code`.
fn aligned(code: u8, size: &str, stack: &str) -> String {
    match size {
        "1" => format!(r"HxH\P{{\A{code};Hm\S{stack};H}}\PHxH"),
        _ => format!(r"HxH\P{{\A{code};Hm{{\H{size}x;\S{stack};}}H}}\PHxH"),
    }
}

#[test]
fn a_stack_goes_by_the_alignment_code() {
    check("arial.ttf", 1, &[
        (aligned(1, "0.7", "2^"), AtLeast, 1.0, [10.0, 26.667, 43.333], &[6.167]),
        (aligned(1, "0.7", "^2"), AtLeast, 1.0, [10.0, 26.667, 43.333], &[-3.195]),
        (aligned(1, "0.7", "2/"), AtLeast, 1.0, [10.0, 26.667, 43.333], &[6.167]),
        (aligned(1, "0.7", "/2"), AtLeast, 1.0, [10.0, 26.667, 43.333], &[-3.195]),
        (aligned(1, "0.7", "1/2"), AtLeast, 1.0, [10.0, 29.862, 46.391], &[6.167, -3.195]),
        (aligned(1, "0.7", "1#2"), AtLeast, 1.0, [10.0, 28.695, 44.057], &[5.000, -2.029]),
        (aligned(1, "0.7", "2#"), AtLeast, 1.0, [10.0, 26.667, 43.333], &[6.167]),
        (aligned(1, "0.7", "#2"), AtLeast, 1.0, [10.0, 26.667, 43.333], &[0.319]),
        (aligned(1, "1", "2^"), AtLeast, 1.0, [10.0, 28.354, 43.374], &[6.667]),
        (aligned(1, "1", "^2"), AtLeast, 1.0, [10.0, 28.354, 43.374], &[-6.708]),
        (aligned(1, "1", "1/2"), AtLeast, 1.0, [10.0, 33.374, 53.415], &[6.667, -6.708]),
        (aligned(2, "0.7", "2^"), AtLeast, 1.0, [10.0, 26.667, 43.333], &[2.971]),
        (aligned(2, "0.7", "^2"), AtLeast, 1.0, [10.0, 26.667, 43.333], &[-6.391]),
        (aligned(2, "0.7", "2/"), AtLeast, 1.0, [10.0, 26.667, 43.333], &[2.971]),
        (aligned(2, "0.7", "/2"), AtLeast, 1.0, [10.0, 26.667, 43.333], &[-6.391]),
        (aligned(2, "0.7", "1/2"), AtLeast, 1.0, [10.0, 26.667, 46.391], &[2.971, -6.391]),
        (aligned(2, "0.7", "1#2"), AtLeast, 1.0, [10.0, 26.667, 44.057], &[2.971, -4.057]),
        (aligned(2, "0.7", "2#"), AtLeast, 1.0, [10.0, 26.667, 43.333], &[7.652]),
        (aligned(2, "0.7", "#2"), AtLeast, 1.0, [10.0, 26.667, 43.333], &[1.805]),
        (aligned(2, "1", "2^"), AtLeast, 1.0, [10.0, 26.667, 43.374], &[-0.041]),
        (aligned(2, "1", "^2"), AtLeast, 1.0, [10.0, 26.667, 43.374], &[-13.415]),
        (aligned(2, "1", "1/2"), AtLeast, 1.0, [10.0, 26.667, 53.415], &[-0.041, -13.415]),
    ]);
}

/// Every height that something stands at, in the first lines of a note.
fn heights(cases: &[(&str, &[f64])]) {
    let mut wrong = Vec::new();
    for (line, want) in cases {
        let Some(glyphs) = drawn("arial.ttf", &middle(line), AtLeast, 1.0, 0.0) else { return };
        let all = down(glyphs.iter());
        if !near(&all[..want.len().min(all.len())], want) {
            wrong.push(format!("{line}: {all:.3?}, BricsCAD {want:.3?}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn smaller_text_goes_by_the_alignment_code() {
    heights(&[
        (r"\A0;Hm{\H0.5x;Hg}H", &[10.0, 26.667, 43.333]),
        (r"\A1;Hm{\H0.5x;Hg}H", &[10.0, 24.167, 26.667, 43.333]),
        (r"\A2;Hm{\H0.5x;Hg}H", &[10.0, 21.667, 26.667, 43.333]),
        (r"\A1;{\H0.5x;Hg}Hm{\H2x;H}", &[10.0, 29.167, 31.667, 36.667, 56.667]),
        (r"\A2;{\H0.5x;Hg}Hm{\H2x;H}", &[10.0, 21.667, 26.667, 36.667, 56.667]),
        (r"\A1;Hm{\H0.7x;\S1/2;}{\H2x;H}", &[10.0, 25.5, 31.667, 34.862, 36.667, 56.667]),
        (r"\A2;Hm{\H0.7x;\S1/2;}{\H2x;H}", &[10.0, 23.695, 26.667, 33.057, 36.667, 56.667]),
        (r"{\H0.5x;\A1;Hg}{\H0.5x;\A2;Hg}Hm", &[10.0, 21.667, 24.167, 26.667, 43.333]),
        (r"\A1;Hm{\H2x;x}H", &[10.0, 31.667, 36.667, 56.667]),
    ]);
}

/// The upper letter, the lower one and the line itself, for letters of other heights and with tails.
#[test]
fn stacked_letters_share_the_difference_between_them() {
    heights(&[
        (r"Hm\Sa/x;H", &[10.0, 24.075, 34.652, 34.816, 48.149]),
        (r"Hm\Sg/x;H", &[10.0, 25.463, 36.040, 37.592]),
        (r"Hm\Sb/x;H", &[10.0, 25.371, 35.948, 37.408]),
        (r"Hm\Sx/g;H", &[10.0, 25.463, 37.592, 39.144]),
        (r"Hm\Sx/x;H", &[10.0, 23.910, 34.488]),
        (r"Hm\Sg/2;H", &[10.0, 26.861, 40.236, 40.389]),
    ]);
}

/// The words of each line, the figures in the line they stand in.
#[test]
fn a_word_does_not_break_at_a_stack() {
    let label = r"HHHHH LONG (Q{\H0.7x;\S/50;}=100mm)";
    let (before, after) = (r"HHHHH LONG {\H0.7x;\S1/2;}LONG", r"HHHHH LONG LON{\H0.7x;\S1/2;}");
    let (apart, long) = (r"HHHHH LONG {\H0.7x;\S1/2;} LONG", r"HHHHHHHHHH{\H0.7x;\S1/2;}HHHHH");
    let mut wrong = Vec::new();
    let cases: [(&str, f64, &[&str]); 15] = [
        (label, 60.0, &["HHHHH", "LONG", "(Q50=100mm)"]),
        (label, 96.0, &["HHHHH LONG", "(Q50=100mm)"]),
        (before, 60.0, &["HHHHH", "LONG", "12LONG"]),
        (before, 88.0, &["HHHHH", "LONG 12LONG"]),
        (before, 140.0, &["HHHHH LONG", "12LONG"]),
        (before, 144.0, &["HHHHH LONG 12LONG"]),
        (after, 76.0, &["HHHHH", "LONG", "LON12"]),
        (after, 80.0, &["HHHHH", "LONG LON12"]),
        (after, 128.0, &["HHHHH LONG", "LON12"]),
        (after, 132.0, &["HHHHH LONG LON12"]),
        (apart, 88.0, &["HHHHH", "LONG 12", "LONG"]),
        (apart, 92.0, &["HHHHH", "LONG 12 LONG"]),
        (apart, 100.0, &["HHHHH LONG", "12 LONG"]),
        (apart, 104.0, &["HHHHH LONG 12", "LONG"]),
        (long, 60.0, &["HHHHHHHHHH12HHHHH"]),
    ];
    for (value, width, want) in cases {
        let Some(mut glyphs) = drawn("arial.ttf", value, AtLeast, 1.0, width) else { return };
        let lines = down(glyphs.iter().filter(|g| !figure(g)));
        glyphs.sort_by(|a, b| a.anchor.x.total_cmp(&b.anchor.x));
        let mut got = vec![String::new(); lines.len()];
        for g in &glyphs {
            let line = lines.iter().position(|l| l + 1e-6 >= -g.anchor.y).expect("a line to stand in");
            got[line].push_str(&g.text);
        }
        let got: Vec<&str> = got.iter().map(|l| l.trim_end()).collect();
        if got != want {
            wrong.push(format!("{value} at {width}: {got:?}, BricsCAD {want:?}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
