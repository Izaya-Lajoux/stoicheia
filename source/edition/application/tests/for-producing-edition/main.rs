//! The edition, driven through its port for producing, with a content that each test chooses
//! and a writer that keeps what it receives.

use edition_application::Edition;
use edition_driven_adapter_for_reading_content_test_double::FixedContent;
use edition_driven_adapter_for_writing_edition_test_double::KeptEdition;
use edition_driven_port_for_reading_content::{
    self as reading, Block, Chapter, Document, Inline, Section,
};
use edition_driven_port_for_writing_edition as writing;
use edition_driving_port_for_producing_edition::ForProducingEdition;

fn place() -> reading::Place {
    reading::Place {
        file: "chapter.source".to_owned(),
        line: 1,
    }
}

fn section(identifier: &str, title: &str, blocks: Vec<Block>) -> Section {
    Section {
        identifier: identifier.to_owned(),
        title: title.to_owned(),
        subtitle: Vec::new(),
        place: place(),
        blocks,
    }
}

fn document(text: Vec<Inline>) -> Document {
    Document {
        chapters: vec![Chapter {
            title: "Ouverture".to_owned(),
            description: Vec::new(),
            place: place(),
            sections: vec![
                section(
                    "premiere",
                    "Première",
                    vec![Block::Paragraph {
                        text,
                        place: place(),
                    }],
                ),
                section("suite", "Suite", Vec::new()),
            ],
        }],
        ..Document::default()
    }
}

#[test]
fn the_writer_receives_numbers_cross_references_and_measures_resolved() {
    let edition = Edition::with_writer(
        FixedContent(Ok(document(vec![
            Inline::CrossReference("suite".to_owned()),
            Inline::Measure("CHAPITRES".to_owned()),
        ]))),
        KeptEdition::default(),
    );
    edition.produce().expect("the edition is produced");
    let written = Edition::into_writer(edition)
        .0
        .into_inner()
        .expect("a document is written");
    let suite = writing::Target {
        identifier: "suite".to_owned(),
        number: "1.2".to_owned(),
        title: "Suite".to_owned(),
    };
    assert_eq!(written.chapters[0].sections[1].target, suite);
    assert_eq!(
        written.chapters[0].sections[0].blocks,
        vec![writing::Block::Paragraph(vec![
            writing::Inline::CrossReference(suite),
            writing::Inline::Text("01 Ouverture".to_owned()),
        ])]
    );
}

#[test]
fn a_measure_that_the_program_does_not_compute_stops_the_edition_and_is_named() {
    let edition = Edition::with_writer(
        FixedContent(Ok(document(vec![Inline::Measure("P_PAGES".to_owned())]))),
        KeptEdition::default(),
    );
    let failure = edition.produce().expect_err("the measure is missing");
    assert_eq!(
        failure.reasons,
        vec!["the measure `P_PAGES`, which this program does not compute".to_owned()]
    );
    assert!(Edition::into_writer(edition).0.into_inner().is_none());
}
