//! A drawing in 2010 or 2013 format (AC1024, AC1027) comes back from a DWG write and read as it went in:
//! linetype text and multi-line attribute definitions with their mask (BricsCAD's DXF of a 2010 / 2013 file showed
//! both lost on a plain save, and the update setting of the fields in the lost attributes with them).

use acadrust::entities::multileader::LineSpacingStyle;
use acadrust::entities::{AttachmentPoint, AttributeDefinition, EntityType, MText, MTextFlag};
use acadrust::io::dwg::{DwgReader, DwgWriter};
use acadrust::tables::{BlockRecord, LineType, LineTypeComplexContent, LineTypeComplexData, LineTypeElement};
use acadrust::types::{DxfVersion, Vector3};
use acadrust::{CadDocument, TableEntry};

const VERSIONS: [DxfVersion; 3] = [DxfVersion::AC1024, DxfVersion::AC1027, DxfVersion::AC1032];

fn round_trip(doc: &CadDocument) -> CadDocument {
    let bytes = DwgWriter::write_to_vec(doc).unwrap();
    DwgReader::from_stream(std::io::Cursor::new(bytes)).read().unwrap()
}

fn text_linetype() -> LineType {
    let mut lt = LineType::new("FENCE_TEST");
    lt.add_element(LineTypeElement::dash(10.0));
    for (length, text) in [(-2.0, "/"), (-2.0, "F")] {
        let mut data = LineTypeComplexData::default();
        data.content = LineTypeComplexContent::Text { text: text.into() };
        lt.add_element(LineTypeElement { length, complex: Some(data) });
    }
    lt
}

#[test]
fn linetype_text_survives_a_write_and_read() {
    for version in VERSIONS {
        let mut doc = CadDocument::with_version(version);
        let mut lt = text_linetype();
        lt.handle = doc.allocate_handle();
        doc.line_types.add(lt).unwrap();
        let back = round_trip(&doc);
        let lt = back.line_types.get("FENCE_TEST").unwrap();
        let texts: Vec<_> = lt.elements.iter().filter_map(|e| e.complex.as_ref().and_then(|c| c.text()).map(str::to_string)).collect();
        assert_eq!(texts, ["/", "F"], "{version:?}");
    }
}

fn masked_mtext() -> MText {
    let mut m = MText::with_value("Default one\\PDefault two", Vector3::new(2.0, 3.0, 0.0));
    m.height = 2.5;
    m.rectangle_width = 30.0;
    m.line_spacing_style = LineSpacingStyle::Exactly;
    m.attachment_point = AttachmentPoint::TopLeft;
    m.background_fill_flags = 3;
    m.background_scale = 1.2;
    m
}

#[test]
fn a_multi_line_attribute_definition_and_its_mask_survive_a_write_and_read() {
    for version in VERSIONS {
        let mut doc = CadDocument::with_version(version);
        let mut record = BlockRecord::new("LABML");
        record.handle = doc.allocate_handle();
        record.block_entity_handle = doc.allocate_handle();
        record.block_end_handle = doc.allocate_handle();
        let block = record.handle;
        doc.block_records.add(record).unwrap();
        let mut def = AttributeDefinition::new("NOTE".into(), "Note".into(), "Default one\\PDefault two".into());
        def.common.owner_handle = block;
        def.insertion_point = Vector3::new(2.0, 3.0, 0.0);
        def.height = 2.5;
        def.is_multiline = true;
        def.mtext_flag = MTextFlag::ConstantMultiLine;
        def.line_count = 2;
        def.embedded_mtext = Some(Box::new(masked_mtext()));
        doc.add_entity(EntityType::AttributeDefinition(def)).unwrap();
        let back = round_trip(&doc);
        let defs: Vec<_> = back.entities().filter_map(|e| if let EntityType::AttributeDefinition(a) = e { Some(a) } else { None }).collect();
        assert_eq!(defs.len(), 1, "{version:?}: one definition, not one per line");
        let d = defs[0];
        assert_eq!(d.tag, "NOTE", "{version:?}");
        assert!(d.is_multiline, "{version:?}");
        assert_eq!(d.mtext_flag, MTextFlag::ConstantMultiLine, "{version:?}");
        let m = d.embedded_mtext.as_ref().unwrap_or_else(|| panic!("{version:?}: the embedded MTEXT is gone"));
        assert_eq!(m.value, "Default one\\PDefault two", "{version:?}");
        assert_eq!(m.background_fill_flags, 3, "{version:?}: the mask");
        assert!((m.background_scale - 1.2).abs() < 1e-9, "{version:?}: the mask scale");
    }
}
