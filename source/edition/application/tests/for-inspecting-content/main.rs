//! The edition, driven through its port for inspecting content, with a content that each test chooses.
//! Each rule of the document has a test that breaks it once, and finds it at its place.

use edition_application::Edition;
use edition_driven_adapter_for_reading_content_test_double::FixedContent;
use edition_driven_port_for_reading_content::{
    self as reading, Block, Chapter, Document, Inline, ReadingError, Row, Section, Table,
};
use edition_driving_port_for_inspecting_content::{
    Breach, Finding, ForInspectingContent, Inspection, Item, ItemKind, Place,
};

const FILE: &str = "chapter.source";

fn place(line: usize) -> reading::Place {
    reading::Place {
        file: FILE.to_owned(),
        line,
    }
}

fn text(value: &str) -> Vec<Inline> {
    vec![Inline::Text(value.to_owned())]
}

fn paragraph(line: usize, value: &str) -> Block {
    Block::Paragraph {
        text: text(value),
        place: place(line),
    }
}

fn table(line: usize, rows: &[&[&str]]) -> Block {
    let row = |index: usize, cells: &[&str]| Row {
        cells: cells.iter().map(|cell| text(cell)).collect(),
        place: place(line + index),
    };
    Block::Table(Table {
        widths: vec![1.0 / 4.0; 4],
        header: row(0, &["Repère", "Référence", "Ce qu’on en tire", "Preuve"]),
        rows: rows
            .iter()
            .enumerate()
            .map(|(index, cells)| row(index + 1, cells))
            .collect(),
    })
}

fn section(identifier: &str, blocks: Vec<Block>) -> Section {
    Section {
        identifier: identifier.to_owned(),
        title: "Titre".to_owned(),
        subtitle: Vec::new(),
        place: place(1),
        blocks,
    }
}

fn document(sections: Vec<Section>) -> Document {
    Document {
        chapters: vec![Chapter {
            title: "Chapitre".to_owned(),
            description: Vec::new(),
            place: place(1),
            sections,
        }],
        ..Document::default()
    }
}

/// A document whose one reference, « Dupont, 1999 », is cited, with the paragraph of the test.
fn with_paragraph(value: &str) -> Document {
    document(vec![
        section(
            "texte",
            vec![
                paragraph(2, "Le découpage suit l’usage établi (Dupont, 1999)."),
                paragraph(3, value),
            ],
        ),
        section(
            "sources",
            vec![table(
                10,
                &[&[
                    "Dupont, 1999",
                    "Jean Dupont, *Un ouvrage*.",
                    "Rien.",
                    "Relue",
                ]],
            )],
        ),
    ])
}

fn inspect(document: Document) -> Inspection {
    Edition::new(FixedContent(Ok(document)))
        .inspect()
        .expect("the content is readable")
}

fn finding(line: usize, breach: Breach) -> Finding {
    Finding {
        place: Place {
            file: FILE.to_owned(),
            line,
        },
        breach,
    }
}

/// The findings of the document whose paragraph at line 3 holds the value.
fn findings_of(value: &str) -> Vec<Finding> {
    inspect(with_paragraph(value)).findings
}

#[test]
fn a_content_that_follows_every_rule_has_no_finding() {
    let mut document =
        with_paragraph("Un port passe un lot, selon RFC 2119 et depuis 2003 ; il DOIT le dire.");
    document.chapters[0].sections[0]
        .blocks
        .push(Block::Paragraph {
            text: vec![Inline::CrossReference("sources".to_owned())],
            place: place(4),
        });
    let inspection = inspect(document);
    assert_eq!(inspection.findings, Vec::new());
    assert_eq!(inspection.counts.sections, 2);
    assert_eq!(inspection.counts.cross_references, 1);
}

#[test]
fn a_cross_reference_to_no_section_is_a_finding_at_its_place() {
    let mut document = with_paragraph("");
    document.chapters[0].sections[0]
        .blocks
        .push(Block::Paragraph {
            text: vec![Inline::Strong(vec![Inline::CrossReference(
                "missing".to_owned(),
            )])],
            place: place(4),
        });
    assert_eq!(
        inspect(document).findings,
        vec![finding(
            4,
            Breach::UnknownCrossReference {
                target: "missing".to_owned(),
            }
        )]
    );
}

#[test]
fn two_sections_of_the_same_name_are_a_finding() {
    let mut second = section("same", Vec::new());
    second.place = place(9);
    let inspection = inspect(document(vec![section("same", Vec::new()), second]));
    assert_eq!(
        inspection.findings,
        vec![finding(
            9,
            Breach::DuplicateSection {
                identifier: "same".to_owned(),
            }
        )]
    );
}

#[test]
fn a_word_of_a_particular_project_is_a_finding() {
    assert_eq!(
        findings_of("Le moteur tourne seul, sans enjeux."),
        vec![finding(
            3,
            Breach::ExcludedWord {
                word: "moteur".to_owned(),
            }
        )]
    );
}

#[test]
fn an_abbreviation_is_a_finding() {
    assert_eq!(
        findings_of("Les ports, les adapters, etc. suivent la même règle."),
        vec![finding(
            3,
            Breach::Abbreviation {
                abbreviation: "etc.".to_owned(),
            }
        )]
    );
}

#[test]
fn a_mark_of_origin_is_a_finding() {
    assert_eq!(
        findings_of("Ce choix est repris tel quel (T)."),
        vec![finding(
            3,
            Breach::MarkOfOrigin {
                mark: "(T)".to_owned(),
            }
        )]
    );
}

#[test]
fn a_word_that_addresses_the_reader_is_a_finding() {
    assert_eq!(
        findings_of("Classe ton composant avant de le ranger."),
        vec![finding(
            3,
            Breach::AddressToTheReader {
                word: "ton".to_owned(),
            }
        )]
    );
}

#[test]
fn a_word_in_capitals_outside_the_list_is_a_finding() {
    assert_eq!(
        findings_of("Le patron est décrit par une API stable."),
        vec![finding(
            3,
            Breach::Capitals {
                word: "API".to_owned(),
            }
        )]
    );
}

#[test]
fn the_title_of_a_work_keeps_its_capitals_and_its_abbreviations() {
    let document = document(vec![
        section("texte", vec![paragraph(2, "Selon Leiba, 2017.")]),
        section(
            "normes",
            vec![table(
                10,
                &[&[
                    "Leiba, 2017",
                    "« Uppercase vs Lowercase in API »",
                    "Rien.",
                    "Relue",
                ]],
            )],
        ),
    ]);
    assert_eq!(inspect(document).findings, Vec::new());
}

#[test]
fn a_term_set_aside_is_a_finding_outside_a_quotation() {
    assert_eq!(
        findings_of("Le glossaire de traduction, et non « noyau », est tenu à jour."),
        vec![finding(
            3,
            Breach::SetAsideTerm {
                term: "glossaire de traduction".to_owned(),
            }
        )]
    );
}

#[test]
fn a_term_set_aside_is_no_finding_in_the_table_of_terms() {
    let document = document(vec![section(
        "table-des-termes",
        vec![paragraph(2, "Le terme noyau partagé est écarté.")],
    )]);
    assert_eq!(inspect(document).findings, Vec::new());
}

#[test]
fn a_reference_that_no_line_cites_is_a_finding_at_its_row() {
    let document = document(vec![section(
        "sources",
        vec![table(
            10,
            &[&[
                "Dupont, 1999",
                "Jean Dupont, *Un ouvrage*.",
                "Rien.",
                "Relue",
            ]],
        )],
    )]);
    assert_eq!(
        inspect(document).findings,
        vec![finding(
            11,
            Breach::UncitedReference {
                reference: "Dupont, 1999".to_owned(),
            }
        )]
    );
}

#[test]
fn a_year_that_cites_no_reference_is_a_finding() {
    assert_eq!(
        findings_of("Le découpage suit l’usage (Durand, 2001), en mars 2002 et depuis 2003."),
        vec![finding(
            3,
            Breach::YearWithoutReference {
                year: "2001".to_owned(),
            }
        )]
    );
}

#[test]
fn the_references_read_in_full_are_those_that_their_last_cell_marks() {
    let inspection = inspect(document(vec![section(
        "sources",
        vec![table(
            10,
            &[
                &["A, 2000", "a", "a", "Relue"],
                &["B, 2000", "b", "b", "Rouverte"],
                &["C, 2000", "c", "c", "Relue"],
            ],
        )],
    )]));
    assert_eq!(inspection.counts.references, 3);
    assert_eq!(inspection.counts.references_read_in_full, 2);
}

#[test]
fn an_unreadable_content_is_an_error_that_names_the_place() {
    let error = ReadingError {
        place: place(7),
        message: "unknown directive".to_owned(),
    };
    let unreadable = Edition::new(FixedContent(Err(error)))
        .inspect()
        .expect_err("the content is unreadable");
    assert_eq!(unreadable.reason, "chapter.source:7: unknown directive");
}

#[test]
fn the_inventory_holds_each_term_row_and_sentence() {
    let document = document(vec![section(
        "table-des-termes",
        vec![
            paragraph(2, "Une phrase. Une autre."),
            table(3, &[&["adapter", "b", "c", "d"]]),
        ],
    )]);
    let inventory = Edition::new(FixedContent(Ok(document)))
        .inventory()
        .expect("the content is readable");
    let item = |kind, text: &str| Item {
        kind,
        text: text.to_owned(),
    };
    assert_eq!(
        inventory,
        vec![
            item(ItemKind::Title, "Chapitre"),
            item(ItemKind::Title, "Titre"),
            item(ItemKind::Sentence, "Une phrase."),
            item(ItemKind::Sentence, "Une autre."),
            item(
                ItemKind::Row,
                "Repère | Référence | Ce qu’on en tire | Preuve"
            ),
            item(ItemKind::Term, "adapter"),
            item(ItemKind::Row, "adapter | b | c | d"),
        ]
    );
}

#[test]
fn a_row_removed_since_the_record_is_lost() {
    let before = with_paragraph("Une phrase.");
    let recorded = Edition::new(FixedContent(Ok(before.clone())))
        .inventory()
        .expect("the content is readable");
    let mut after = before;
    let Block::Table(references) = &mut after.chapters[0].sections[1].blocks[0] else {
        panic!("the block is a table");
    };
    references.rows.clear();
    let comparison = Edition::new(FixedContent(Ok(after)))
        .compare(&recorded)
        .expect("the content is readable");
    assert_eq!(
        comparison.lost,
        vec![Item {
            kind: ItemKind::Row,
            text: "Dupont, 1999 | Jean Dupont, *Un ouvrage*. | Rien. | Relue".to_owned(),
        }]
    );
    assert!(comparison.added.is_empty());
}

fn figure(name: &str) -> reading::Figure {
    reading::Figure {
        name: name.to_owned(),
        caption: text("Une légende."),
        caption_place: place(1),
        data: reading::FigureData::Text(text("Un texte.")),
        data_place: reading::Place {
            file: format!("figures/{name}.json"),
            line: 0,
        },
    }
}

#[test]
fn a_call_of_a_missing_figure_and_a_figure_never_called_are_findings() {
    let mut document = document(vec![section(
        "texte",
        vec![
            Block::Figure {
                name: "missing".to_owned(),
                place: place(5),
            },
            Block::Generated {
                name: "carte".to_owned(),
                place: place(6),
            },
        ],
    )]);
    document.figures = vec![figure("decisions"), figure("alone")];
    assert_eq!(
        inspect(document).findings,
        vec![
            finding(
                5,
                Breach::UnknownFigure {
                    name: "missing".to_owned(),
                }
            ),
            Finding {
                place: Place {
                    file: "figures/alone.json".to_owned(),
                    line: 0,
                },
                breach: Breach::UncalledFigure {
                    name: "alone".to_owned(),
                },
            },
        ]
    );
}

#[test]
fn a_block_that_no_edition_computes_is_a_finding() {
    let document = document(vec![section(
        "texte",
        vec![Block::Generated {
            name: "inconnu".to_owned(),
            place: place(4),
        }],
    )]);
    assert_eq!(
        inspect(document).findings,
        vec![finding(
            4,
            Breach::UnknownGenerated {
                name: "inconnu".to_owned(),
            }
        )]
    );
}

fn decision(line: usize, title: &str, verdict: &str, induced: &str) -> Block {
    Block::Entry(reading::Entry {
        title: text(title),
        path: Vec::new(),
        verdict: verdict.to_owned(),
        rubrics: vec![reading::Rubric {
            name: "Problèmes induits".to_owned(),
            text: text(induced),
            place: place(line + 1),
        }],
        place: place(line),
    })
}

#[test]
fn a_decision_without_default_and_a_link_to_no_decision_are_findings() {
    let document = document(vec![section(
        "decisions",
        vec![
            decision(
                10,
                "D1 · Le déploiement",
                "par défaut : un processus",
                "D2 reçoit le coût.",
            ),
            decision(
                20,
                "D2 · Les frontières",
                "un module",
                "D14 devient indispensable.",
            ),
        ],
    )]);
    assert_eq!(
        inspect(document).findings,
        vec![
            finding(
                20,
                Breach::DecisionWithoutDefault {
                    identifier: "D2".to_owned(),
                }
            ),
            finding(
                21,
                Breach::UnknownDecision {
                    target: "D14".to_owned(),
                }
            ),
        ]
    );
}

#[test]
fn a_measure_that_the_program_does_not_know_is_a_finding() {
    let mut document = with_paragraph("");
    document.chapters[0].sections[0]
        .blocks
        .push(Block::Paragraph {
            text: vec![
                Inline::Measure("LIENS".to_owned()),
                Inline::Measure("INCONNUE".to_owned()),
            ],
            place: place(4),
        });
    assert_eq!(
        inspect(document).findings,
        vec![finding(
            4,
            Breach::UnknownMeasure {
                name: "INCONNUE".to_owned(),
            }
        )]
    );
}

#[test]
fn decisions_that_no_longer_reach_each_other_contradict_the_map() {
    let map = Block::Generated {
        name: "carte".to_owned(),
        place: place(5),
    };
    let connected = document(vec![section(
        "decisions",
        vec![
            map.clone(),
            decision(10, "D1 · Un", "par défaut : un", "D2 reçoit."),
            decision(20, "D2 · Deux", "par défaut : deux", "D1 reçoit."),
        ],
    )]);
    assert_eq!(inspect(connected).findings, Vec::new());
    let broken = document(vec![section(
        "decisions",
        vec![
            map,
            decision(10, "D1 · Un", "par défaut : un", "D2 reçoit."),
            decision(20, "D2 · Deux", "par défaut : deux", "Rien."),
        ],
    )]);
    assert_eq!(
        inspect(broken).findings,
        vec![finding(5, Breach::DecisionsNotStronglyConnected)]
    );
}
