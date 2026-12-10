//! The edition, driven through its port for inspecting content, with a content that each test chooses.

use edition_application::Edition;
use edition_driven_adapter_for_reading_content_test_double::FixedContent;
use edition_driven_port_for_reading_content::{
    Block, Chapter, Document, Inline, ReadingError, Section, Table,
};
use edition_driving_port_for_inspecting_content::{Finding, ForInspectingContent};

fn text(value: &str) -> Vec<Inline> {
    vec![Inline::Text(value.to_owned())]
}

fn section(identifier: &str, blocks: Vec<Block>) -> Section {
    Section {
        identifier: identifier.to_owned(),
        title: identifier.to_owned(),
        subtitle: Vec::new(),
        blocks,
    }
}

fn document(sections: Vec<Section>) -> Document {
    Document {
        chapters: vec![Chapter {
            title: "Chapter".to_owned(),
            description: Vec::new(),
            sections,
        }],
        ..Document::default()
    }
}

fn inspect(document: Document) -> edition_driving_port_for_inspecting_content::Inspection {
    Edition::new(FixedContent(Ok(document)))
        .inspect()
        .expect("the content is readable")
}

#[test]
fn a_consistent_content_has_no_finding() {
    let reference = Block::Paragraph(vec![Inline::CrossReference("second".to_owned())]);
    let inspection = inspect(document(vec![
        section("first", vec![reference]),
        section("second", Vec::new()),
    ]));
    assert_eq!(inspection.findings, Vec::new());
    assert_eq!(inspection.counts.sections, 2);
    assert_eq!(inspection.counts.cross_references, 1);
}

#[test]
fn a_cross_reference_to_no_section_is_a_finding_that_names_its_place() {
    let reference = Block::Paragraph(vec![Inline::Strong(vec![Inline::CrossReference(
        "missing".to_owned(),
    )])]);
    let inspection = inspect(document(vec![section("first", vec![reference])]));
    assert_eq!(
        inspection.findings,
        vec![Finding::UnknownCrossReference {
            location: "first".to_owned(),
            target: "missing".to_owned(),
        }]
    );
}

#[test]
fn two_sections_of_the_same_name_are_a_finding() {
    let inspection = inspect(document(vec![
        section("same", Vec::new()),
        section("same", Vec::new()),
    ]));
    assert_eq!(
        inspection.findings,
        vec![Finding::DuplicateSection {
            identifier: "same".to_owned(),
        }]
    );
}

#[test]
fn the_references_read_in_full_are_those_that_their_last_cell_marks() {
    let row = |mark: &str| vec![text("Author, 2000"), text(mark)];
    let table = Block::Table(Table {
        widths: vec![0.5, 0.5],
        header: vec![text("Reference"), text("Proof")],
        rows: vec![row("Relue"), row("Rouverte"), row("Relue")],
    });
    let inspection = inspect(document(vec![section("sources", vec![table])]));
    assert_eq!(inspection.counts.references, 3);
    assert_eq!(inspection.counts.references_read_in_full, 2);
}

#[test]
fn an_unreadable_content_is_an_error_that_names_the_place() {
    let error = ReadingError {
        file: "chapter.source".to_owned(),
        line: 7,
        message: "unknown directive".to_owned(),
    };
    let unreadable = Edition::new(FixedContent(Err(error)))
        .inspect()
        .expect_err("the content is unreadable");
    assert_eq!(unreadable.reason, "chapter.source:7: unknown directive");
}
