//! The rules of the document that hold whatever the edition:
//! what is counted, what must agree, what the text never holds, and what a change must not lose.

mod decisions;
mod edition;
mod inventory;
mod measures;
mod rules;
mod words;

pub use edition::edition;
pub use inventory::{compare, inventory};
pub use rules::findings;

use edition_driven_port_for_reading_content::{
    Block, Document, FigureData, Inline, Place, Section, Table,
};
use edition_driving_port_for_inspecting_content::Counts;
use std::borrow::Cow;

/// The section whose first table lists the terms.
const TERMS: &str = "table-des-termes";
/// The sections whose tables list the references.
const REFERENCES: [&str; 2] = ["normes", "sources"];
/// What the last cell of a reference says when the reference was read again in full.
const READ_IN_FULL: &str = "Relue";

pub fn counts(document: &Document) -> Counts {
    let mut counts = Counts {
        chapters: document.chapters.len(),
        sections: document.sections().count(),
        ..Counts::default()
    };
    for section in document.sections() {
        for block in &section.blocks {
            count_kind(block, &mut counts);
        }
    }
    for text in texts(document) {
        for_each_inline(&text.inlines, &mut |inline| match inline {
            Inline::Formula(_) => counts.inline_formulas += 1,
            Inline::CrossReference(_) => counts.cross_references += 1,
            _ => {}
        });
    }
    counts.terms = first_table(document, TERMS).map_or(0, |table| table.rows.len());
    for identifier in REFERENCES {
        if let Some(table) = first_table(document, identifier) {
            counts.references += table.rows.len();
            counts.references_read_in_full += table
                .rows
                .iter()
                .filter(|row| {
                    row.cells
                        .last()
                        .is_some_and(|cell| plain_text(cell).trim() == READ_IN_FULL)
                })
                .count();
        }
    }
    counts
}

/// A text of the document, with what the rules need to know of where it stands.
pub struct Text<'document> {
    pub place: &'document Place,
    /// The section that holds it; none on the cover, in the navigation and in a chapter heading.
    pub section: Option<&'document str>,
    /// Its column, from 0, when it is a cell of a table.
    pub column: Option<usize>,
    pub inlines: Cow<'document, [Inline]>,
}

/// Every text that a reader reads: the cover, the navigation, the figures,
/// then the chapters in their order.
/// The names of a tree are left out: they are names in a repository, written as is, like code.
pub fn texts(document: &Document) -> Vec<Text<'_>> {
    let mut texts = Vec::new();
    let mut push = |place, section, column, inlines| {
        texts.push(Text {
            place,
            section,
            column,
            inlines,
        });
    };
    for rubric in &document.cover {
        push(&rubric.place, None, None, Cow::Borrowed(&rubric.text[..]));
    }
    for entry in &document.navigation {
        push(&entry.place, None, None, owned(&entry.label));
    }
    for figure in &document.figures {
        push(
            &figure.caption_place,
            None,
            None,
            Cow::Borrowed(&figure.caption[..]),
        );
        for_each_figure_text(&figure.data, &mut |inlines| {
            push(&figure.data_place, None, None, Cow::Borrowed(inlines));
        });
    }
    for chapter in &document.chapters {
        push(&chapter.place, None, None, owned(&chapter.title));
        push(
            &chapter.place,
            None,
            None,
            Cow::Borrowed(&chapter.description[..]),
        );
        for section in &chapter.sections {
            let name = Some(section.identifier.as_str());
            push(&section.place, name, None, owned(&section.title));
            push(
                &section.place,
                name,
                None,
                Cow::Borrowed(&section.subtitle[..]),
            );
            for block in &section.blocks {
                for_each_text(block, &mut |place, column, inlines| {
                    push(place, name, column, inlines);
                });
            }
        }
    }
    texts
}

fn owned(text: &str) -> Cow<'static, [Inline]> {
    Cow::Owned(vec![Inline::Text(text.to_owned())])
}

/// Every text of the data of a figure.
fn for_each_figure_text<'data>(data: &'data FigureData, visit: &mut dyn FnMut(&'data [Inline])) {
    match data {
        FigureData::Text(text) => visit(text),
        FigureData::Number(_) => {}
        FigureData::List(values) => values
            .iter()
            .for_each(|value| for_each_figure_text(value, visit)),
        FigureData::Record(fields) => fields
            .iter()
            .for_each(|(_, value)| for_each_figure_text(value, visit)),
    }
}

/// Every text that the block holds, those of its inner blocks included.
fn for_each_text<'block>(
    block: &'block Block,
    visit: &mut dyn FnMut(&'block Place, Option<usize>, Cow<'block, [Inline]>),
) {
    match block {
        Block::Paragraph { text, place } => visit(place, None, Cow::Borrowed(text)),
        Block::List(items) => {
            for item in items {
                visit(&item.place, None, Cow::Borrowed(&item.text));
            }
        }
        Block::Table(table) => {
            for row in std::iter::once(&table.header).chain(&table.rows) {
                for (column, cell) in row.cells.iter().enumerate() {
                    visit(&row.place, Some(column), Cow::Borrowed(cell));
                }
            }
        }
        Block::Entry(entry) => {
            visit(&entry.place, None, Cow::Borrowed(&entry.title));
            visit(&entry.place, None, Cow::Borrowed(&entry.path));
            visit(&entry.place, None, owned(&entry.verdict));
            for rubric in &entry.rubrics {
                visit(&rubric.place, None, owned(&rubric.name));
                visit(&rubric.place, None, Cow::Borrowed(&rubric.text));
            }
        }
        Block::Framed {
            title,
            place,
            blocks,
        } => {
            visit(place, None, Cow::Borrowed(title));
            for inner in blocks {
                for_each_text(inner, visit);
            }
        }
        Block::Tree(tree) => {
            for line in &tree.lines {
                visit(&line.place, None, Cow::Borrowed(&line.comment));
            }
        }
        Block::Figure { .. }
        | Block::DisplayFormula(_)
        | Block::Generated { .. }
        | Block::Outline => {}
    }
}

fn first_table<'document>(
    document: &'document Document,
    identifier: &str,
) -> Option<&'document Table> {
    tables(document, identifier).next()
}

/// The tables of the section, in their order.
fn tables<'document>(
    document: &'document Document,
    identifier: &str,
) -> impl Iterator<Item = &'document Table> {
    let section: Option<&Section> = document
        .sections()
        .find(|section| section.identifier == identifier);
    section
        .into_iter()
        .flat_map(|section| &section.blocks)
        .filter_map(|block| match block {
            Block::Table(table) => Some(table),
            _ => None,
        })
}

/// Counts the block by its kind, and its inner blocks by theirs.
fn count_kind(block: &Block, counts: &mut Counts) {
    match block {
        Block::Table(_) => counts.tables += 1,
        Block::Entry(_) => counts.entries += 1,
        Block::Figure { .. } => counts.figures += 1,
        Block::DisplayFormula(_) => counts.display_formulas += 1,
        Block::Framed { blocks, .. } => {
            for inner in blocks {
                count_kind(inner, counts);
            }
        }
        _ => {}
    }
}

/// Every piece of the text, those inside strong and emphasis included.
fn for_each_inline(inlines: &[Inline], visit: &mut dyn FnMut(&Inline)) {
    for inline in inlines {
        visit(inline);
        if let Inline::Strong(inner) | Inline::Emphasis(inner) = inline {
            for_each_inline(inner, visit);
        }
    }
}

/// The text without its marks.
fn plain_text(inlines: &[Inline]) -> String {
    let mut text = String::new();
    for_each_inline(inlines, &mut |inline| {
        if let Inline::Text(value) | Inline::Code(value) | Inline::Formula(value) = inline {
            text.push_str(value);
        }
    });
    text
}

/// The words of the text, as a reader reads them: a space in place of each code, formula,
/// cross-reference, link and measure, which the rules on words do not apply to.
fn prose(inlines: &[Inline]) -> String {
    let mut text = String::new();
    for_each_inline(inlines, &mut |inline| match inline {
        Inline::Text(value) => text.push_str(value),
        Inline::Strong(_) | Inline::Emphasis(_) => {}
        Inline::Code(_)
        | Inline::Formula(_)
        | Inline::CrossReference(_)
        | Inline::Link(_)
        | Inline::Measure(_) => text.push(' '),
    });
    text
}
