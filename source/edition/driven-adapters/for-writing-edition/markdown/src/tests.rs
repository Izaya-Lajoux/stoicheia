//! The Markdown, read back by a CommonMark parser: its words are those of the document,
//! nothing lost, and nothing added but the numbers of the chapters and the sections.

use super::*;
use edition_driven_port_for_writing_edition::{
    Chapter, Figure, ListItem, Rubric, Section, TreeLine,
};
use pulldown_cmark::{Event, Options, Parser};
use std::collections::BTreeMap;

fn text(value: &str) -> Text {
    vec![Inline::Text(value.to_owned())]
}

fn target(identifier: &str, number: &str, title: &str) -> Target {
    Target {
        identifier: identifier.to_owned(),
        number: number.to_owned(),
        title: title.to_owned(),
    }
}

/// A document that holds each kind of block and each kind of piece once,
/// with the characters that Markdown reads as marks.
fn document() -> Document {
    let first = target("premiere", "1.1", "Première section");
    let section = Section {
        target: first.clone(),
        subtitle: text("Un sous-titre"),
        blocks: vec![
            Block::Paragraph(vec![
                Inline::Text(
                    "Un texte avec * étoile, _ trait, # dièse, | barre et $ dollar ; voir "
                        .to_owned(),
                ),
                Inline::CrossReference(first.clone()),
                Inline::Text(" et ".to_owned()),
                Inline::Strong(text("fort")),
                Inline::Emphasis(text("emphase")),
                Inline::Code("a`b".to_owned()),
                Inline::Formula("x_{i} + y".to_owned()),
                Inline::Link("https://example.org/page".to_owned()),
            ]),
            Block::List(vec![
                ListItem {
                    number: Some(1),
                    text: text("premier point"),
                },
                ListItem {
                    number: None,
                    text: text("point libre"),
                },
            ]),
            Block::Table(Table {
                widths: vec![0.5, 0.5],
                header: vec![text("Colonne"), text("Autre")],
                rows: vec![vec![
                    text("une | case"),
                    vec![Inline::Formula("a|b".to_owned())],
                ]],
            }),
            Block::Entry(Entry {
                title: text("Une entrée"),
                path: vec![Inline::Code("module/".to_owned())],
                verdict: "par défaut : rien".to_owned(),
                rubrics: vec![Rubric {
                    name: "Source".to_owned(),
                    text: text("Une rubrique"),
                }],
            }),
            Block::Figure(Figure {
                name: "figure".to_owned(),
                caption: text("Une légende"),
                data: FigureData::Record(vec![
                    ("a".to_owned(), FigureData::Text(text("donnée"))),
                    ("b".to_owned(), FigureData::Number(0.3)),
                ]),
            }),
            Block::DisplayFormula(vec!["E &= m c^2".to_owned()]),
            Block::Framed {
                title: text("Encadré"),
                blocks: vec![Block::Paragraph(text("Dedans"))],
            },
            Block::Tree(Tree {
                caption: "Un arbre".to_owned(),
                lines: vec![
                    TreeLine {
                        depth: 0,
                        name: "racine/".to_owned(),
                        comment: Vec::new(),
                        strong: false,
                    },
                    TreeLine {
                        depth: 1,
                        name: "feuille".to_owned(),
                        comment: text("commentaire"),
                        strong: true,
                    },
                ],
            }),
            Block::Outline,
        ],
    };
    Document {
        cover: vec![
            Rubric {
                name: "Titre".to_owned(),
                text: text("Le titre"),
            },
            Rubric {
                name: "Résumé".to_owned(),
                text: text("Un résumé"),
            },
        ],
        navigation: vec![(first, "Aller".to_owned())],
        chapters: vec![Chapter {
            number: 1,
            title: "Ouverture".to_owned(),
            description: text("Une description"),
            sections: vec![section],
        }],
    }
}

/// How many times each word stands in the text.
fn words(text: &str, counts: &mut BTreeMap<String, usize>) {
    for word in text
        .split(|character: char| !character.is_alphanumeric())
        .filter(|word| !word.is_empty())
    {
        *counts.entry(word.to_owned()).or_default() += 1;
    }
}

/// The words that a reader of the Markdown reads: its text, code and formulas.
fn words_of_the_markdown(markdown: &str) -> BTreeMap<String, usize> {
    let mut counts = BTreeMap::new();
    let options = Options::ENABLE_TABLES | Options::ENABLE_MATH;
    for event in Parser::new_ext(markdown, options) {
        if let Event::Text(value)
        | Event::Code(value)
        | Event::InlineMath(value)
        | Event::DisplayMath(value) = event
        {
            words(&value, &mut counts);
        }
    }
    counts
}

/// The words of the document, each text once where it stands; a cross-reference reads as its number.
fn words_of_the_document(document: &Document) -> BTreeMap<String, usize> {
    fn inline_words(text: &[Inline], counts: &mut BTreeMap<String, usize>) {
        for piece in text {
            match piece {
                Inline::Text(value)
                | Inline::Code(value)
                | Inline::Formula(value)
                | Inline::Link(value) => words(value, counts),
                Inline::Strong(inner) | Inline::Emphasis(inner) => inline_words(inner, counts),
                Inline::CrossReference(target) => words(&target.number, counts),
            }
        }
    }
    fn data_words(data: &FigureData, counts: &mut BTreeMap<String, usize>) {
        match data {
            FigureData::Text(text) => inline_words(text, counts),
            FigureData::Number(number) => words(&number.to_string(), counts),
            FigureData::List(values) => values.iter().for_each(|value| data_words(value, counts)),
            FigureData::Record(fields) => fields
                .iter()
                .for_each(|(_, value)| data_words(value, counts)),
        }
    }
    fn block_words(block: &Block, document: &Document, counts: &mut BTreeMap<String, usize>) {
        match block {
            Block::Paragraph(text) => inline_words(text, counts),
            Block::List(items) => {
                for item in items {
                    inline_words(&item.text, counts);
                }
            }
            Block::Table(table) => {
                for cell in table.header.iter().chain(table.rows.iter().flatten()) {
                    inline_words(cell, counts);
                }
            }
            Block::Entry(entry) => {
                inline_words(&entry.title, counts);
                inline_words(&entry.path, counts);
                words(&entry.verdict, counts);
                for rubric in &entry.rubrics {
                    words(&rubric.name, counts);
                    inline_words(&rubric.text, counts);
                }
            }
            Block::Figure(figure) => {
                inline_words(&figure.caption, counts);
                data_words(&figure.data, counts);
            }
            Block::DisplayFormula(formulas) => {
                for formula in formulas {
                    words(formula, counts);
                }
            }
            Block::Framed { title, blocks } => {
                inline_words(title, counts);
                for inner in blocks {
                    block_words(inner, document, counts);
                }
            }
            Block::Tree(tree) => {
                words(&tree.caption, counts);
                for line in &tree.lines {
                    words(&line.name, counts);
                    inline_words(&line.comment, counts);
                }
            }
            Block::Outline => {
                for chapter in &document.chapters {
                    words(&chapter.title, counts);
                    for section in &chapter.sections {
                        words(&section.target.title, counts);
                    }
                }
            }
        }
    }
    let mut counts = BTreeMap::new();
    for rubric in &document.cover {
        inline_words(&rubric.text, &mut counts);
    }
    for (_, label) in &document.navigation {
        words(label, &mut counts);
    }
    for chapter in &document.chapters {
        words(&chapter.title, &mut counts);
        inline_words(&chapter.description, &mut counts);
        for section in &chapter.sections {
            words(&section.target.title, &mut counts);
            inline_words(&section.subtitle, &mut counts);
            for block in &section.blocks {
                block_words(block, document, &mut counts);
            }
        }
    }
    counts
}

/// The numbers that the form adds: of each chapter, twice with the outline,
/// and of each section, twice with the outline.
fn numbers(document: &Document) -> BTreeMap<String, usize> {
    let mut counts = BTreeMap::new();
    for chapter in &document.chapters {
        for _ in 0..2 {
            words(&format!("{:02}", chapter.number), &mut counts);
        }
        for section in &chapter.sections {
            for _ in 0..2 {
                words(&section.target.number, &mut counts);
            }
        }
    }
    counts
}

#[test]
fn the_markdown_holds_the_words_of_the_document_and_nothing_else() {
    let document = document();
    let markdown = render(&document);
    let mut expected = words_of_the_document(&document);
    for (word, count) in numbers(&document) {
        *expected.entry(word).or_default() += count;
    }
    assert_eq!(words_of_the_markdown(&markdown), expected, "{markdown}");
}

#[test]
fn a_mark_inside_a_text_stays_text() {
    let markdown = render(&document());
    assert!(markdown.contains(r"avec \* étoile, \_ trait, \# dièse, \| barre et \$ dollar"));
    assert!(markdown.contains("``a`b``"));
}
