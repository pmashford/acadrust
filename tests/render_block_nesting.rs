//! A block that leads back to itself through a multileader's content or a
//! leader's arrow ends.
#![cfg(feature = "render")]

use acadrust::entities::multileader::LeaderContentType;
use acadrust::entities::{EntityType, Leader, MultiLeader};
use acadrust::render::{compile, CompileOptions};
use acadrust::tables::{BlockRecord, DimStyle, TableEntry};
use acadrust::types::{Handle, Vector3};
use acadrust::CadDocument;

/// Runs `draw` in a process of its own: a stack that overflows takes its
/// process with it. `name` is the calling test's.
fn ends(name: &str, draw: fn()) {
    const CHILD: &str = "ACADRUST_NESTING_CHILD";
    if std::env::var_os(CHILD).is_some() {
        draw();
        return;
    }
    let status = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", name])
        .env(CHILD, "1")
        .status()
        .unwrap();
    assert!(status.success(), "{status}");
}

fn block(document: &mut CadDocument, name: &str) -> Handle {
    let mut record = BlockRecord::new(name);
    record.handle = document.allocate_handle();
    record.block_entity_handle = document.allocate_handle();
    record.block_end_handle = document.allocate_handle();
    let handle = record.handle;
    document.block_records.add(record).unwrap();
    handle
}

/// A multileader in `owner` (model space when null) that shows the block `content`.
fn showing(document: &mut CadDocument, owner: Handle, content: Handle) {
    let mut leader = MultiLeader::with_text(
        "",
        Vector3::new(20.0, 20.0, 0.0),
        vec![Vector3::ZERO, Vector3::new(15.0, 20.0, 0.0)],
    );
    leader.common.owner_handle = owner;
    leader.content_type = LeaderContentType::Block;
    leader.block_content_handle = Some(content);
    let context = &mut leader.context;
    context.has_text_contents = false;
    context.has_block_contents = true;
    context.block_content_handle = Some(content);
    context.block_content_location = Vector3::new(30.0, 20.0, 0.0);
    document
        .add_entity(EntityType::MultiLeader(Box::new(leader)))
        .unwrap();
}

fn draw(document: &CadDocument) {
    let scene = compile(document, &CompileOptions::default());
    assert!(!scene.strokes.is_empty());
    assert!(scene.skipped.iter().any(|s| s.reason == "block cycle"), "{:?}", scene.skipped);
}

#[test]
fn a_multileader_in_its_own_content() {
    ends("a_multileader_in_its_own_content", || {
        let mut document = CadDocument::new();
        let own = block(&mut document, "OWN");
        showing(&mut document, own, own);
        showing(&mut document, Handle::NULL, own);
        draw(&document);
    });
}

#[test]
fn two_multileaders_whose_contents_lead_back() {
    ends("two_multileaders_whose_contents_lead_back", || {
        let mut document = CadDocument::new();
        let first = block(&mut document, "FIRST");
        let second = block(&mut document, "SECOND");
        showing(&mut document, first, second);
        showing(&mut document, second, first);
        showing(&mut document, Handle::NULL, first);
        draw(&document);
    });
}

#[test]
fn a_leader_in_its_own_arrow() {
    ends("a_leader_in_its_own_arrow", || {
        let mut document = CadDocument::new();
        let arrow = block(&mut document, "ARROW");
        let mut style = DimStyle::new("L");
        style.set_handle(document.allocate_handle());
        style.dimasz = 3.0;
        style.dimldrblk = arrow;
        document.dim_styles.add(style).unwrap();
        for owner in [arrow, Handle::NULL] {
            let mut leader = Leader::two_point(Vector3::ZERO, Vector3::new(20.0, 0.0, 0.0));
            leader.dimension_style = "L".to_string();
            leader.common.owner_handle = owner;
            document.add_entity(EntityType::Leader(Box::new(leader))).unwrap();
        }
        draw(&document);
    });
}
