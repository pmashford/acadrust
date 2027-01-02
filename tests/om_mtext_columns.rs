//! How BricsCAD V27 fills the columns of an MTEXT too long for them (measured
//! off its plots): each column fills to its height, 0 being no limit, and what is
//! left runs down one more column. With automatic height there are as many
//! columns as the text needs.
#![cfg(feature = "render")]

use acadrust::entities::{EntityType, MText};
use acadrust::render::{compile, CompileOptions};
use acadrust::types::Vector3;
use acadrust::CadDocument;

fn note(lines: usize) -> MText {
    let mut mtext = MText::with_value(vec!["I"; lines].join("\\P"), Vector3::ZERO).with_height(10.0);
    mtext.column_data.width = 90.0;
    mtext.column_data.gutter = 10.0;
    mtext
}

/// A note with a height for each column.
fn manual(heights: &[f64], lines: usize) -> MText {
    let mut mtext = note(lines);
    mtext.column_data.column_type = 2;
    mtext.column_data.column_count = heights.len() as i32;
    mtext.column_data.heights = heights.to_vec();
    mtext
}

/// How many lines, 10 high, stand in each column.
fn filled(mtext: MText) -> Vec<usize> {
    let mut doc = CadDocument::new();
    doc.add_entity(EntityType::MText(Box::new(mtext))).unwrap();
    let scene = compile(&doc, &CompileOptions::default());
    let mut columns: Vec<std::collections::BTreeSet<i64>> = Vec::new();
    for stroke in &scene.strokes {
        let column = (stroke.points[0].x / 100.0) as usize;
        columns.resize(columns.len().max(column + 1), Default::default());
        let foot = stroke.points.iter().map(|p| p.y).fold(f64::MAX, f64::min);
        // The line: 16.67 from one to the next, the first 10 down.
        columns[column].insert(((-foot - 10.0) / (50.0 / 3.0)).ceil() as i64);
    }
    columns.iter().map(|lines| lines.len()).collect()
}

#[test]
fn a_last_column_of_height_0_runs_on() {
    assert_eq!(filled(manual(&[30.0, 0.0], 9)), [2, 7]);
}

#[test]
fn what_is_left_runs_down_one_more_column() {
    assert_eq!(filled(manual(&[30.0, 30.0], 9)), [2, 2, 5]);
}

#[test]
fn each_column_has_its_own_height() {
    assert_eq!(filled(manual(&[30.0, 50.0, 0.0], 9)), [2, 3, 4]);
}

/// Such a note is stored with a count of 0.
#[test]
fn columns_of_automatic_height_are_as_many_as_needed() {
    let mut mtext = note(7);
    mtext.column_data.column_type = 2;
    mtext.column_data.auto_height = true;
    mtext.rectangle_height = Some(30.0);
    assert_eq!(filled(mtext), [2, 2, 2, 1]);
}

#[test]
fn what_a_static_note_has_left_runs_down_one_more_column() {
    let mut mtext = note(9);
    mtext.column_data.column_type = 1;
    mtext.column_data.column_count = 2;
    mtext.rectangle_height = Some(30.0);
    assert_eq!(filled(mtext), [2, 2, 5]);
}

/// A program often stores a note as one column with a height.
#[test]
fn a_note_of_one_column_runs_on_in_a_second() {
    assert_eq!(filled(manual(&[30.0], 9)), [2, 7]);
    assert_eq!(filled(manual(&[-2.9], 9)), [9]);
    for column_type in [1, 2] {
        // without a height of its own the column has the note's
        let mut mtext = note(9);
        mtext.column_data.column_type = column_type;
        mtext.column_data.column_count = 1;
        mtext.rectangle_height = Some(30.0);
        assert_eq!(filled(mtext), [2, 7], "type {column_type}");
    }
}

#[test]
fn a_height_of_0_stands_over_the_notes_own() {
    let mut mtext = manual(&[0.0], 9);
    mtext.rectangle_height = Some(30.0);
    assert_eq!(filled(mtext), [9]);
}

#[test]
fn automatic_height_means_nothing_in_a_static_note() {
    let mut mtext = note(9);
    mtext.column_data.column_type = 1;
    mtext.column_data.column_count = 2;
    mtext.column_data.auto_height = true;
    mtext.rectangle_height = Some(30.0);
    assert_eq!(filled(mtext), [2, 2, 5]);
}
