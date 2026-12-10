//! The rules of the document that hold whatever the edition: what is counted, and what must agree.

use edition_driven_port_for_reading_content::{Block, Document, Inline, Section, Table};
use edition_driving_port_for_inspecting_content::{Counts, Finding};
use std::collections::BTreeSet;

/// The section whose first table lists the terms.
const TERMS: &str = "table-des-termes";
/// The sections whose first table lists the references.
const REFERENCES: [&str; 2] = ["normes", "sources"];
/// What the last cell of a reference says when the reference was read again in full.
const READ_IN_FULL: &str = "Relue";

pub fn counts(document: &Document) -> Counts {
    let mut counts = Counts {
        chapters: document.chapters.len(),
        sections: document.sections().count(),
        ..Counts::default()
    };
    for chapter in &document.chapters {
        count_inlines(&chapter.description, &mut counts);
        for section in &chapter.sections {
            count_inlines(&section.subtitle, &mut counts);
            for block in &section.blocks {
                count_kind(block, &mut counts);
                for_each_text(block, &mut |inlines| count_inlines(inlines, &mut counts));
            }
        }
    }
    counts.terms = first_table(document, TERMS).map_or(0, |table| table.rows.len());
    for identifier in REFERENCES {
        if let Some(table) = first_table(document, identifier) {
            counts.references += table.rows.len();
            counts.references_read_in_full += table
                .rows
                .iter()
                .filter(|row| {
                    row.last()
                        .is_some_and(|cell| plain_text(cell).trim() == READ_IN_FULL)
                })
                .count();
        }
    }
    counts
}

pub fn findings(document: &Document) -> Vec<Finding> {
    let mut findings = Vec::new();
    let mut identifiers = BTreeSet::new();
    for section in document.sections() {
        if !identifiers.insert(section.identifier.as_str()) {
            findings.push(Finding::DuplicateSection {
                identifier: section.identifier.clone(),
            });
        }
    }
    let mut check = |location: &str, inlines: &[Inline]| {
        for_each_inline(inlines, &mut |inline| {
            if let Inline::CrossReference(target) = inline
                && !identifiers.contains(target.as_str())
            {
                findings.push(Finding::UnknownCrossReference {
                    location: location.to_owned(),
                    target: target.clone(),
                });
            }
        });
    };
    for entry in &document.navigation {
        check(
            "navigation",
            &[Inline::CrossReference(entry.section.clone())],
        );
    }
    for chapter in &document.chapters {
        check(&chapter.title, &chapter.description);
        for section in &chapter.sections {
            check(&section.identifier, &section.subtitle);
            for block in &section.blocks {
                for_each_text(block, &mut |inlines| check(&section.identifier, inlines));
            }
        }
    }
    findings
}

fn first_table<'document>(
    document: &'document Document,
    identifier: &str,
) -> Option<&'document Table> {
    let section: &Section = document
        .sections()
        .find(|section| section.identifier == identifier)?;
    section.blocks.iter().find_map(|block| match block {
        Block::Table(table) => Some(table),
        _ => None,
    })
}

/// Counts the block by its kind, and its inner blocks by theirs.
fn count_kind(block: &Block, counts: &mut Counts) {
    match block {
        Block::Table(_) => counts.tables += 1,
        Block::Entry(_) => counts.entries += 1,
        Block::Figure(_) => counts.figures += 1,
        Block::DisplayFormula(_) => counts.display_formulas += 1,
        Block::Framed { blocks, .. } => {
            for inner in blocks {
                count_kind(inner, counts);
            }
        }
        _ => {}
    }
}

fn count_inlines(inlines: &[Inline], counts: &mut Counts) {
    for_each_inline(inlines, &mut |inline| match inline {
        Inline::Formula(_) => counts.inline_formulas += 1,
        Inline::CrossReference(_) => counts.cross_references += 1,
        _ => {}
    });
}

/// Every text that the block holds, those of its inner blocks included.
fn for_each_text(block: &Block, visit: &mut dyn FnMut(&[Inline])) {
    match block {
        Block::Paragraph(text) => visit(text),
        Block::List(items) => items.iter().for_each(|item| visit(&item.text)),
        Block::Table(table) => {
            for cell in table.header.iter().chain(table.rows.iter().flatten()) {
                visit(cell);
            }
        }
        Block::Entry(entry) => {
            visit(&entry.title);
            visit(&entry.path);
            entry.rubrics.iter().for_each(|rubric| visit(&rubric.text));
        }
        Block::Framed { title, blocks } => {
            visit(title);
            for inner in blocks {
                for_each_text(inner, visit);
            }
        }
        Block::Tree(tree) => tree.lines.iter().for_each(|line| visit(&line.comment)),
        Block::Figure(_)
        | Block::DisplayFormula(_)
        | Block::Generated(_)
        | Block::Outline
        | Block::PageBreak => {}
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
