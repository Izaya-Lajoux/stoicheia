//! The translation of the document as the reader read it into the document as a writer writes it:
//! numbers, cross-references, measures, figures and computed blocks resolved.

use super::decisions::{Decision, decisions};
use super::measures::measures;
use super::rules::SET_ASIDE_TERMS;
use edition_driven_port_for_reading_content as reading;
use edition_driven_port_for_writing_edition as writing;
use std::collections::BTreeMap;

/// The computed block that lists the default choice of each decision.
const DEFAULTS: &str = "defauts";
/// The computed block that draws the links between the decisions.
const MAP: &str = "carte";
/// The figure that holds the labels of the map of the decisions.
const MAP_FIGURE: &str = "decisions";
/// The marks of a cell of the map, in the order of its signs: a link, no link, the decision itself.
const MAP_SIGNS: [&str; 3] = ["●", "·", "—"];

/// The document to write, or each reason why it cannot be written.
pub fn edition(document: &reading::Document) -> Result<writing::Document, Vec<String>> {
    let mut translation = Translation {
        targets: targets(document),
        measures: measures(document, SET_ASIDE_TERMS.len()),
        figures: &document.figures,
        decisions: decisions(document),
        missing: Vec::new(),
    };
    let edition = writing::Document {
        cover: document
            .cover
            .iter()
            .map(|rubric| translation.rubric(rubric))
            .collect(),
        navigation: document
            .navigation
            .iter()
            .filter_map(|entry| {
                Some((
                    translation.targets.get(&entry.section)?.clone(),
                    entry.label.clone(),
                ))
            })
            .collect(),
        chapters: document
            .chapters
            .iter()
            .enumerate()
            .map(|(index, chapter)| writing::Chapter {
                number: index + 1,
                title: chapter.title.clone(),
                description: translation.text(&chapter.description),
                sections: chapter
                    .sections
                    .iter()
                    .map(|section| writing::Section {
                        target: translation.targets[&section.identifier].clone(),
                        subtitle: translation.text(&section.subtitle),
                        blocks: translation.blocks(&section.blocks),
                    })
                    .collect(),
            })
            .collect(),
    };
    if translation.missing.is_empty() {
        Ok(edition)
    } else {
        translation.missing.dedup();
        Err(translation.missing)
    }
}

/// Each section, by its identifier, with its number.
fn targets(document: &reading::Document) -> BTreeMap<String, writing::Target> {
    let mut targets = BTreeMap::new();
    for (chapter_index, chapter) in document.chapters.iter().enumerate() {
        for (section_index, section) in chapter.sections.iter().enumerate() {
            targets.insert(
                section.identifier.clone(),
                writing::Target {
                    identifier: section.identifier.clone(),
                    number: format!("{}.{}", chapter_index + 1, section_index + 1),
                    title: section.title.clone(),
                },
            );
        }
    }
    targets
}

struct Translation<'document> {
    targets: BTreeMap<String, writing::Target>,
    measures: BTreeMap<&'static str, String>,
    figures: &'document [reading::Figure],
    decisions: Vec<Decision<'document>>,
    /// What the content names and this translation cannot give, with its place.
    missing: Vec<String>,
}

impl Translation<'_> {
    fn rubric(&mut self, rubric: &reading::Rubric) -> writing::Rubric {
        writing::Rubric {
            name: rubric.name.clone(),
            text: self.text(&rubric.text),
        }
    }

    fn text(&mut self, inlines: &[reading::Inline]) -> writing::Text {
        inlines
            .iter()
            .map(|inline| match inline {
                reading::Inline::Text(value) => writing::Inline::Text(value.clone()),
                reading::Inline::Strong(inner) => writing::Inline::Strong(self.text(inner)),
                reading::Inline::Emphasis(inner) => writing::Inline::Emphasis(self.text(inner)),
                reading::Inline::Code(value) => writing::Inline::Code(value.clone()),
                reading::Inline::Formula(value) => writing::Inline::Formula(value.clone()),
                reading::Inline::Link(address) => writing::Inline::Link(address.clone()),
                reading::Inline::CrossReference(target) => {
                    if let Some(found) = self.targets.get(target) {
                        writing::Inline::CrossReference(found.clone())
                    } else {
                        self.missing.push(format!(
                            "cross-reference to `{target}`, which names no section"
                        ));
                        writing::Inline::Text(String::new())
                    }
                }
                reading::Inline::Measure(name) => {
                    if let Some(value) = self.measures.get(name.as_str()) {
                        writing::Inline::Text(value.clone())
                    } else {
                        self.missing.push(format!(
                            "the measure `{name}`, which this program does not compute"
                        ));
                        writing::Inline::Text(String::new())
                    }
                }
            })
            .collect()
    }

    fn blocks(&mut self, blocks: &[reading::Block]) -> Vec<writing::Block> {
        let mut translated = Vec::new();
        for block in blocks {
            match block {
                reading::Block::Paragraph { text, .. } => {
                    translated.push(writing::Block::Paragraph(self.text(text)));
                }
                reading::Block::List(items) => translated.push(writing::Block::List(
                    items
                        .iter()
                        .map(|item| writing::ListItem {
                            number: item.number,
                            text: self.text(&item.text),
                        })
                        .collect(),
                )),
                reading::Block::Table(table) => {
                    translated.push(writing::Block::Table(writing::Table {
                        widths: table.widths.clone(),
                        header: table
                            .header
                            .cells
                            .iter()
                            .map(|cell| self.text(cell))
                            .collect(),
                        rows: table
                            .rows
                            .iter()
                            .map(|row| row.cells.iter().map(|cell| self.text(cell)).collect())
                            .collect(),
                    }));
                }
                reading::Block::Entry(entry) => {
                    translated.push(writing::Block::Entry(writing::Entry {
                        title: self.text(&entry.title),
                        path: self.text(&entry.path),
                        verdict: entry.verdict.clone(),
                        rubrics: entry
                            .rubrics
                            .iter()
                            .map(|rubric| self.rubric(rubric))
                            .collect(),
                    }));
                }
                reading::Block::Figure { name, .. } => {
                    if let Some(figure) = self.figure(name) {
                        translated.push(writing::Block::Figure(figure));
                    }
                }
                reading::Block::DisplayFormula(lines) => {
                    translated.push(writing::Block::DisplayFormula(lines.clone()));
                }
                reading::Block::Framed { title, blocks, .. } => {
                    translated.push(writing::Block::Framed {
                        title: self.text(title),
                        blocks: self.blocks(blocks),
                    });
                }
                reading::Block::Tree(tree) => {
                    translated.push(writing::Block::Tree(writing::Tree {
                        caption: tree.caption.clone(),
                        lines: tree
                            .lines
                            .iter()
                            .map(|line| writing::TreeLine {
                                depth: line.depth,
                                name: line.name.clone(),
                                comment: self.text(&line.comment),
                                strong: line.strong,
                            })
                            .collect(),
                    }));
                }
                reading::Block::Outline => translated.push(writing::Block::Outline),
                reading::Block::Generated { name, .. } => match name.as_str() {
                    DEFAULTS => translated.push(self.defaults()),
                    MAP => translated.extend(self.map()),
                    _ => self.missing.push(format!(
                        "the computed block `{name}`, which no edition computes"
                    )),
                },
            }
        }
        translated
    }

    fn figure(&mut self, name: &str) -> Option<writing::Figure> {
        let Some(figure) = self.figures.iter().find(|figure| figure.name == name) else {
            self.missing
                .push(format!("the figure `{name}`, which does not exist"));
            return None;
        };
        Some(writing::Figure {
            name: figure.name.clone(),
            caption: self.text(&figure.caption),
            data: self.figure_data(&figure.data),
        })
    }

    fn figure_data(&mut self, data: &reading::FigureData) -> writing::FigureData {
        match data {
            reading::FigureData::Text(text) => writing::FigureData::Text(self.text(text)),
            reading::FigureData::Number(number) => writing::FigureData::Number(*number),
            reading::FigureData::List(values) => writing::FigureData::List(
                values.iter().map(|value| self.figure_data(value)).collect(),
            ),
            reading::FigureData::Record(fields) => writing::FigureData::Record(
                fields
                    .iter()
                    .map(|(name, value)| (name.clone(), self.figure_data(value)))
                    .collect(),
            ),
        }
    }

    /// One item per decision: its identifier, its title and its default choice.
    fn defaults(&self) -> writing::Block {
        writing::Block::List(
            self.decisions
                .iter()
                .map(|decision| writing::ListItem {
                    number: None,
                    text: vec![
                        writing::Inline::Strong(vec![writing::Inline::Text(
                            decision.identifier.clone(),
                        )]),
                        writing::Inline::Text(format!(
                            " {} : {}.",
                            decision.title, decision.default
                        )),
                    ],
                })
                .collect(),
        )
    }

    /// The figure of the map, then its matrix: a row per decision that creates a problem,
    /// a column per decision that receives it, and the totals.
    fn map(&mut self) -> Vec<writing::Block> {
        let Some(figure) = self.figure(MAP_FIGURE) else {
            return Vec::new();
        };
        let label = |field: &str| match &figure.data {
            writing::FigureData::Record(fields) => fields
                .iter()
                .find(|(name, _)| name == field)
                .and_then(|(_, value)| match value {
                    writing::FigureData::Text(text) => Some(text.clone()),
                    _ => None,
                })
                .unwrap_or_default(),
            _ => Vec::new(),
        };
        let plain = |text: String| vec![writing::Inline::Text(text)];
        let identifiers: Vec<&str> = self
            .decisions
            .iter()
            .map(|decision| decision.identifier.as_str())
            .collect();
        let mut header = vec![label("coin")];
        header.extend(
            identifiers
                .iter()
                .map(|identifier| plain((*identifier).to_owned())),
        );
        header.push(label("total_des_lignes"));
        let mut rows = Vec::new();
        let mut received = vec![0; identifiers.len()];
        for decision in &self.decisions {
            let mut row = vec![vec![
                writing::Inline::Strong(plain(decision.identifier.clone())),
                writing::Inline::Text(format!(" {}", decision.title)),
            ]];
            for (column, identifier) in identifiers.iter().enumerate() {
                let linked = decision
                    .links
                    .iter()
                    .any(|(target, _)| target == identifier);
                received[column] += usize::from(linked);
                let sign = if *identifier == decision.identifier {
                    MAP_SIGNS[2]
                } else if linked {
                    MAP_SIGNS[0]
                } else {
                    MAP_SIGNS[1]
                };
                row.push(plain(sign.to_owned()));
            }
            row.push(plain(decision.links.len().to_string()));
            rows.push(row);
        }
        let mut totals = vec![label("total_des_colonnes")];
        totals.extend(received.iter().map(|count| plain(count.to_string())));
        totals.push(plain(received.iter().sum::<usize>().to_string()));
        rows.push(totals);
        let columns = header.len();
        vec![
            writing::Block::Figure(figure),
            writing::Block::Table(writing::Table {
                widths: vec![1.0 / columns as f64; columns],
                header,
                rows,
            }),
        ]
    }
}
