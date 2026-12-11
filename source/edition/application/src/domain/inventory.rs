//! What a change must not lose: each term, row and sentence of the content, figures included,
//! so that a loss shows whatever its reason, even when every other check passes.

use super::{TERMS, first_table};
use edition_driven_port_for_reading_content::{Block, Document, FigureData, Inline};
use edition_driving_port_for_inspecting_content::{Comparison, Item, ItemKind};
use std::collections::HashMap;

/// What separates the cells of a row in an item.
const CELL_SEPARATOR: &str = " | ";

pub fn inventory(document: &Document) -> Vec<Item> {
    let mut items = Vec::new();
    for rubric in &document.cover {
        sentences(&mut items, &rubric.text);
    }
    for entry in &document.navigation {
        item(
            &mut items,
            ItemKind::Row,
            format!("{}{CELL_SEPARATOR}{}", entry.section, entry.label),
        );
    }
    for figure in &document.figures {
        sentences(&mut items, &figure.caption);
        figure_rows(&mut items, &figure.name, &figure.data);
    }
    let terms = first_table(document, TERMS);
    for chapter in &document.chapters {
        item(&mut items, ItemKind::Title, chapter.title.clone());
        sentences(&mut items, &chapter.description);
        for section in &chapter.sections {
            item(&mut items, ItemKind::Title, section.title.clone());
            sentences(&mut items, &section.subtitle);
            for block in &section.blocks {
                block_items(&mut items, block, terms);
            }
        }
    }
    items
}

fn block_items(
    items: &mut Vec<Item>,
    block: &Block,
    terms: Option<&edition_driven_port_for_reading_content::Table>,
) {
    match block {
        Block::Paragraph { text, .. } => sentences(items, text),
        Block::List(list) => {
            for list_item in list {
                sentences(items, &list_item.text);
            }
        }
        Block::Table(table) => {
            let is_terms = terms.is_some_and(|terms| std::ptr::eq(terms, table));
            for row in std::iter::once(&table.header).chain(&table.rows) {
                let cells: Vec<String> = row.cells.iter().map(|cell| marked(cell)).collect();
                if is_terms && !std::ptr::eq(row, &table.header) {
                    item(
                        items,
                        ItemKind::Term,
                        cells.first().cloned().unwrap_or_default(),
                    );
                }
                item(items, ItemKind::Row, cells.join(CELL_SEPARATOR));
            }
        }
        Block::Entry(entry) => {
            item(items, ItemKind::Title, marked(&entry.title));
            item(
                items,
                ItemKind::Row,
                format!("{}{CELL_SEPARATOR}{}", marked(&entry.path), entry.verdict),
            );
            for rubric in &entry.rubrics {
                item(items, ItemKind::Title, rubric.name.clone());
                sentences(items, &rubric.text);
            }
        }
        Block::Framed { title, blocks, .. } => {
            item(items, ItemKind::Title, marked(title));
            for inner in blocks {
                block_items(items, inner, terms);
            }
        }
        Block::Tree(tree) => {
            item(items, ItemKind::Title, tree.caption.clone());
            for line in &tree.lines {
                item(
                    items,
                    ItemKind::Row,
                    format!("{}{CELL_SEPARATOR}{}", line.name, marked(&line.comment)),
                );
            }
        }
        Block::DisplayFormula(formulas) => {
            for formula in formulas {
                item(items, ItemKind::Formula, formula.clone());
            }
        }
        Block::Figure { name, .. } => item(items, ItemKind::Figure, name.clone()),
        Block::Generated { name, .. } => item(items, ItemKind::Generated, name.clone()),
        // Where the outline stands belongs to the form.
        Block::Outline => {}
    }
}

/// One row per text or number of the data: its path from the name of the figure, then its value.
fn figure_rows(items: &mut Vec<Item>, path: &str, data: &FigureData) {
    match data {
        FigureData::Text(text) => item(
            items,
            ItemKind::Row,
            format!("{path}{CELL_SEPARATOR}{}", marked(text)),
        ),
        FigureData::Number(number) => item(
            items,
            ItemKind::Row,
            format!("{path}{CELL_SEPARATOR}{number}"),
        ),
        FigureData::List(values) => {
            for (index, value) in values.iter().enumerate() {
                figure_rows(items, &format!("{path}/{index}"), value);
            }
        }
        FigureData::Record(fields) => {
            for (name, value) in fields {
                figure_rows(items, &format!("{path}/{name}"), value);
            }
        }
    }
}

fn item(items: &mut Vec<Item>, kind: ItemKind, text: String) {
    let text = text.trim();
    if !text.is_empty() {
        items.push(Item {
            kind,
            text: text.to_owned(),
        });
    }
}

/// One item per sentence: a sentence ends after `.`, `?`, `!` or `…` that a space follows.
fn sentences(items: &mut Vec<Item>, inlines: &[Inline]) {
    let text = marked(inlines);
    let mut start = 0;
    let mut previous = None;
    for (index, character) in text.char_indices() {
        if character == ' ' && matches!(previous, Some('.' | '?' | '!' | '…')) {
            item(items, ItemKind::Sentence, text[start..index].to_owned());
            start = index;
        }
        previous = Some(character);
    }
    item(items, ItemKind::Sentence, text[start..].to_owned());
}

/// The text with its marks, in a notation of the inventory that Markdown inspires:
/// a change of a mark is a change of the text.
fn marked(inlines: &[Inline]) -> String {
    let mut text = String::new();
    for inline in inlines {
        match inline {
            Inline::Text(value) => text.push_str(value),
            Inline::Strong(inner) => {
                text.push_str("**");
                text.push_str(&marked(inner));
                text.push_str("**");
            }
            Inline::Emphasis(inner) => {
                text.push('*');
                text.push_str(&marked(inner));
                text.push('*');
            }
            Inline::Code(value) => {
                text.push('`');
                text.push_str(value);
                text.push('`');
            }
            Inline::Formula(value) => {
                text.push('$');
                text.push_str(value);
                text.push('$');
            }
            Inline::CrossReference(target) => {
                text.push_str("[[");
                text.push_str(target);
                text.push_str("]]");
            }
            Inline::Link(address) => {
                text.push('<');
                text.push_str(address);
                text.push('>');
            }
            Inline::Measure(name) => {
                text.push_str("{{");
                text.push_str(name);
                text.push_str("}}");
            }
        }
    }
    text
}

/// What the record holds that the content no longer holds, and the reverse.
/// Each item counts as many times as it appears; its place in the order does not count.
pub fn compare(recorded: &[Item], current: &[Item]) -> Comparison {
    Comparison {
        lost: missing(recorded, current),
        added: missing(current, recorded),
    }
}

/// The items of `from`, in their order, that `other` does not hold as many times.
fn missing(from: &[Item], other: &[Item]) -> Vec<Item> {
    let mut available: HashMap<&Item, usize> = HashMap::new();
    for item in other {
        *available.entry(item).or_default() += 1;
    }
    from.iter()
        .filter(|item| {
            available
                .get_mut(item)
                .filter(|count| **count > 0)
                .map(|count| *count -= 1)
                .is_none()
        })
        .cloned()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(kind: ItemKind, text: &str) -> Item {
        Item {
            kind,
            text: text.to_owned(),
        }
    }

    #[test]
    fn a_paragraph_gives_one_item_per_sentence_with_its_marks() {
        let mut items = Vec::new();
        sentences(
            &mut items,
            &[
                Inline::Text("Un port. Un ".to_owned()),
                Inline::Code("adapter".to_owned()),
                Inline::Text(" ? Oui.".to_owned()),
            ],
        );
        let texts: Vec<_> = items.iter().map(|item| item.text.as_str()).collect();
        assert_eq!(texts, ["Un port.", "Un `adapter` ?", "Oui."]);
    }

    #[test]
    fn an_item_counts_as_many_times_as_it_appears() {
        let row = item(ItemKind::Row, "a | b");
        let sentence = item(ItemKind::Sentence, "Une phrase.");
        let comparison = compare(
            &[row.clone(), row.clone(), sentence.clone()],
            &[sentence, row.clone()],
        );
        assert_eq!(comparison.lost, vec![row]);
        assert!(comparison.added.is_empty());
    }
}
