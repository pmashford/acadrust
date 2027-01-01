//! The picture block of a table takes a cell's text height, alignment and
//! margins from the row and column overrides too, not only from the cell and the table
//! style. A table scaled as a whole states the text height on each row.
//! What is stated for the whole table, in its base style or in the record of a
//! table older than R2010, comes before the table style too.

use acadrust::entities::table::{CellStyle, CellStylePropertyFlags as P, LegacyTableStyleOverride};
use acadrust::entities::{MText, Table};
use acadrust::types::{Handle, Vector3};
use acadrust::{CadDocument, EntityType};

fn texts(doc: &CadDocument, table: Handle) -> Vec<MText> {
    let EntityType::Table(table) = doc.get_entity(table).unwrap() else {
        panic!("expected table");
    };
    doc.block_records
        .get(&table.block_name)
        .unwrap()
        .entity_handles
        .iter()
        .filter_map(|handle| match doc.get_entity(*handle) {
            Some(EntityType::MText(text)) => Some((**text).clone()),
            _ => None,
        })
        .collect()
}

fn overriding(flags: P) -> CellStyle {
    CellStyle {
        override_flags: flags.bits() as i32,
        ..CellStyle::new()
    }
}

fn table() -> Table {
    let mut table = Table::new(Vector3::ZERO, 2, 2);
    for (row, name) in [(0, ["A1", "B1"]), (1, ["A2", "B2"])] {
        table.rows[row].height = 10.0;
        for (col, text) in name.into_iter().enumerate() {
            table.set_cell_text(row, col, text);
        }
    }
    for column in &mut table.columns {
        column.width = 20.0;
    }
    table
}

#[test]
fn row_and_column_text_height_overrides_reach_the_picture() {
    let mut doc = CadDocument::new();
    let mut table = table();
    // Row 2 states a height; column B states another, which wins where they cross.
    let mut row = overriding(P::TEXT_HEIGHT);
    row.text_height = 2.0;
    table.rows[1].style = Some(row);
    let mut column = overriding(P::TEXT_HEIGHT);
    column.text_height = 3.0;
    table.columns[1].style = Some(column);
    // A cell's own content height still wins over both.
    let own = &mut table.rows[1].cells[1].contents[0];
    own.format_override_flags |= P::TEXT_HEIGHT.bits() as i32;
    own.text_height = 1.25;
    let handle = doc.add_entity(EntityType::Table(Box::new(table))).unwrap();

    assert!(doc.refresh_table_block(handle));
    let texts = texts(&doc, handle);
    let height = |name: &str| texts.iter().find(|t| t.value == name).unwrap().height;
    let plain = height("A1");
    assert!(plain > 0.0 && plain != 2.0 && plain != 3.0);
    assert_eq!(height("B1"), 3.0);
    assert_eq!(height("A2"), 2.0);
    assert_eq!(height("B2"), 1.25);
}

#[test]
fn margin_overrides_place_the_text_and_set_its_width() {
    let mut doc = CadDocument::new();
    let mut table = table();
    // Cell A1 states its own margins; row 2 states them for its cells.
    let margins = P::MARGIN_LEFT | P::MARGIN_TOP | P::MARGIN_RIGHT | P::MARGIN_BOTTOM;
    let mut own = overriding(margins | P::ALIGNMENT);
    own.alignment = 1;
    (
        own.margin_left,
        own.margin_top,
        own.margin_right,
        own.margin_bottom,
    ) = (1.0, 2.0, 3.0, 4.0);
    table.rows[0].cells[0].style = Some(own);
    let mut row = overriding(margins);
    (
        row.margin_left,
        row.margin_top,
        row.margin_right,
        row.margin_bottom,
    ) = (0.5, 0.75, 0.5, 0.75);
    table.rows[1].style = Some(row);
    let mut right_bottom = overriding(P::ALIGNMENT);
    right_bottom.alignment = 9;
    table.rows[1].cells[1].style = Some(right_bottom);
    let handle = doc.add_entity(EntityType::Table(Box::new(table))).unwrap();

    assert!(doc.refresh_table_block(handle));
    let texts = texts(&doc, handle);
    let text = |name: &str| texts.iter().find(|t| t.value == name).unwrap();
    let near = |a: f64, b: f64| (a - b).abs() < 1e-9;

    let a1 = text("A1");
    assert!(near(a1.insertion_point.x, 1.0), "{}", a1.insertion_point.x);
    assert!(near(a1.insertion_point.y, -2.0), "{}", a1.insertion_point.y);
    assert!(
        near(a1.rectangle_width, 20.0 - 1.0 - 3.0),
        "{}",
        a1.rectangle_width
    );

    let b2 = text("B2");
    assert!(
        near(b2.insertion_point.x, 40.0 - 0.5),
        "{}",
        b2.insertion_point.x
    );
    assert!(
        near(b2.insertion_point.y, -(20.0 - 0.75)),
        "{}",
        b2.insertion_point.y
    );
    assert!(
        near(b2.rectangle_width, 20.0 - 0.5 - 0.5),
        "{}",
        b2.rectangle_width
    );

    // Without an override the table style's margins stay in use.
    let b1 = text("B1");
    assert!(b1.rectangle_width > 20.0 - 1.0, "{}", b1.rectangle_width);
}

#[test]
fn row_and_column_alignment_overrides_reach_the_picture() {
    use acadrust::entities::AttachmentPoint;
    let mut doc = CadDocument::new();
    let mut table = table();
    // Row 2 is bottom left; column B is middle right, which wins where they cross.
    let mut row = overriding(P::ALIGNMENT);
    row.alignment = 7;
    table.rows[1].style = Some(row);
    let mut column = overriding(P::ALIGNMENT);
    column.alignment = 6;
    table.columns[1].style = Some(column);
    let handle = doc.add_entity(EntityType::Table(Box::new(table))).unwrap();

    assert!(doc.refresh_table_block(handle));
    let texts = texts(&doc, handle);
    let attachment = |name: &str| {
        texts
            .iter()
            .find(|t| t.value == name)
            .unwrap()
            .attachment_point
    };
    assert_eq!(attachment("A2"), AttachmentPoint::BottomLeft);
    assert_eq!(attachment("B1"), AttachmentPoint::MiddleRight);
    assert_eq!(attachment("B2"), AttachmentPoint::MiddleRight);
    assert_ne!(attachment("A1"), AttachmentPoint::BottomLeft);
    assert_ne!(attachment("A1"), AttachmentPoint::MiddleRight);
}

/// A title, a header and two data rows, with what the older record states.
fn older_texts(record: LegacyTableStyleOverride) -> Vec<MText> {
    let mut doc = CadDocument::new();
    let mut table = Table::new(Vector3::ZERO, 4, 1);
    table.columns[0].width = 20.0;
    for (row, text) in ["TITLE", "HEADER", "A", "B"].into_iter().enumerate() {
        table.rows[row].height = 10.0;
        table.set_cell_text(row, 0, text);
    }
    table.legacy_style_override = Some(record);
    let mut top = overriding(P::ALIGNMENT);
    top.alignment = 1;
    table.rows[2].style = Some(top);
    // A cell's own height still wins.
    let own = &mut table.rows[3].cells[0].contents[0];
    own.format_override_flags |= P::TEXT_HEIGHT.bits() as i32;
    own.text_height = 1.25;
    let handle = doc.add_entity(EntityType::Table(Box::new(table))).unwrap();
    assert!(doc.refresh_table_block(handle));
    texts(&doc, handle)
}

fn height(texts: &[MText], name: &str) -> f64 {
    texts.iter().find(|t| t.value == name).unwrap().height
}

#[test]
fn text_heights_of_the_older_record_reach_the_picture() {
    let plain = older_texts(LegacyTableStyleOverride::default());
    let all = older_texts(LegacyTableStyleOverride {
        flags: 0x70_0000,
        row_heights: vec![3.0, 2.5, 2.0],
        ..Default::default()
    });
    let stated = ["TITLE", "HEADER", "A", "B"].map(|name| height(&all, name));
    assert_eq!(stated, [3.0, 2.5, 2.0, 1.25]);
    // The record holds only the heights its flags name: here the data rows'.
    let data = older_texts(LegacyTableStyleOverride {
        flags: 0x40_0000,
        row_heights: vec![2.0],
        ..Default::default()
    });
    assert_eq!(height(&data, "A"), 2.0);
    assert_eq!(height(&data, "HEADER"), height(&plain, "HEADER"));
    assert_eq!(height(&data, "TITLE"), height(&plain, "TITLE"));
}

#[test]
fn margins_of_the_older_record_reach_the_picture() {
    let texts = older_texts(LegacyTableStyleOverride {
        flags: 0x18,
        horizontal_cell_margin: Some(1.0),
        vertical_cell_margin: Some(2.0),
        ..Default::default()
    });
    let a = texts.iter().find(|t| t.value == "A").unwrap();
    let placed = (a.insertion_point.x, a.insertion_point.y, a.rectangle_width);
    assert_eq!(placed, (1.0, -22.0, 18.0));
}

#[test]
fn margins_of_the_whole_table_reach_the_picture() {
    let mut doc = CadDocument::new();
    let mut table = table();
    let margins = P::MARGIN_LEFT | P::MARGIN_TOP | P::MARGIN_RIGHT | P::MARGIN_BOTTOM;
    let mut base = overriding(margins);
    (
        base.margin_left,
        base.margin_top,
        base.margin_right,
        base.margin_bottom,
    ) = (1.0, 2.0, 3.0, 4.0);
    table.base_style = Some(base);
    let mut top_left = overriding(P::ALIGNMENT);
    top_left.alignment = 1;
    table.rows[0].style = Some(top_left);
    // A row's own margin still wins over the whole table's.
    let mut row = overriding(P::MARGIN_LEFT | P::ALIGNMENT);
    (row.margin_left, row.alignment) = (0.5, 7);
    table.rows[1].style = Some(row);
    let handle = doc.add_entity(EntityType::Table(Box::new(table))).unwrap();

    assert!(doc.refresh_table_block(handle));
    let texts = texts(&doc, handle);
    let placed = |name: &str| {
        let t = texts.iter().find(|t| t.value == name).unwrap();
        (t.insertion_point.x, t.insertion_point.y, t.rectangle_width)
    };
    assert_eq!(placed("A1"), (1.0, -2.0, 16.0));
    assert_eq!(placed("A2"), (0.5, -16.0, 16.5));
}

fn fixed_text_style(doc: &mut CadDocument, name: &str, height: f64) -> Handle {
    let mut style = acadrust::tables::TextStyle::new(name);
    (style.handle, style.height) = (doc.allocate_handle(), height);
    let handle = style.handle;
    doc.text_styles.add(style).unwrap();
    handle
}

/// Where no height is stated, a text style of a fixed height gives its own,
/// not the table style's height (measured in BricsCAD).
#[test]
fn a_fixed_text_style_height_comes_before_the_table_styles() {
    use acadrust::objects::ObjectType;
    let mut doc = CadDocument::new();
    let notes = fixed_text_style(&mut doc, "NOTES", 2.0);
    let marks = fixed_text_style(&mut doc, "MARKS", 3.0);
    let style = doc.objects.iter_mut().find_map(|(handle, object)| {
        let ObjectType::TableStyle(style) = object else {
            return None;
        };
        style.set_all_text_styles("NOTES", Some(notes));
        for (_, named) in &mut style.modern_overrides {
            named.cell_style.content_format.text_style = notes;
        }
        Some(*handle)
    });
    let mut table = table();
    table.table_style_handle = Some(style.unwrap());
    // Row 2 states a height, cell B1 a text style, and cell B2 both.
    let mut row = overriding(P::TEXT_HEIGHT);
    row.text_height = 1.5;
    table.rows[1].style = Some(row);
    for (row, flags) in [(0, P::TEXT_STYLE), (1, P::TEXT_STYLE | P::TEXT_HEIGHT)] {
        let own = &mut table.rows[row].cells[1].contents[0];
        own.format_override_flags |= flags.bits() as i32;
        own.text_style_handle = Some(marks);
        own.text_height = 1.25;
    }
    let handle = doc.add_entity(EntityType::Table(Box::new(table))).unwrap();

    assert!(doc.refresh_table_block(handle));
    let texts = texts(&doc, handle);
    let drawn = ["A1", "B1", "A2", "B2"].map(|name| height(&texts, name));
    assert_eq!(drawn, [2.0, 3.0, 1.5, 1.25]);
}

/// The heights of A1, B1, A2 and B2 where the whole table states `base`, row 2
/// a height and cell B2 another.
fn heights_under(mut doc: CadDocument, base: CellStyle) -> [f64; 4] {
    let mut table = table();
    table.base_style = Some(base);
    let mut row = overriding(P::TEXT_HEIGHT);
    row.text_height = 1.5;
    table.rows[1].style = Some(row);
    let own = &mut table.rows[1].cells[1].contents[0];
    own.format_override_flags |= P::TEXT_HEIGHT.bits() as i32;
    own.text_height = 1.25;
    // The text style of column B has a fixed height.
    let mut column = overriding(P::TEXT_STYLE);
    column.text_style_handle = Some(fixed_text_style(&mut doc, "MARKS", 3.0));
    table.columns[1].style = Some(column);
    let handle = doc.add_entity(EntityType::Table(Box::new(table))).unwrap();
    assert!(doc.refresh_table_block(handle));
    let texts = texts(&doc, handle);
    ["A1", "B1", "A2", "B2"].map(|name| height(&texts, name))
}

#[test]
fn text_height_of_the_whole_table_reaches_the_picture() {
    let mut base = overriding(P::TEXT_HEIGHT);
    base.text_height = 2.0;
    // It comes before any text style's fixed height.
    assert_eq!(
        heights_under(CadDocument::new(), base),
        [2.0, 2.0, 1.5, 1.25]
    );
}

#[test]
fn fixed_height_of_the_whole_tables_text_style_reaches_the_picture() {
    let mut doc = CadDocument::new();
    let mut base = overriding(P::TEXT_STYLE);
    base.text_style_handle = Some(fixed_text_style(&mut doc, "NOTES", 2.0));
    // The column's own text style comes before the whole table's.
    assert_eq!(heights_under(doc, base), [2.0, 3.0, 1.5, 1.25]);
}
