//! The measures: values that the content names, `{{NAME}}`, and that the program computes
//! from the content, so that no count is written by hand.

use super::decisions::{Decision, decisions};
use super::{READ_IN_FULL, REFERENCES, TERMS, first_table, plain_text, tables};
use edition_driven_port_for_reading_content::{Block, Document};
use std::collections::BTreeMap;

/// What separates the items of a measure that lists them, and the chapters of the cover.
const ITEM_SEPARATOR: &str = " ; ";
const CHAPTER_SEPARATOR: &str = " · ";
/// How many decisions a ranking names, those that tie with the last included.
const RANKED: usize = 3;

/// The measures that only an edition with pages gives, or that the checks of a former chain gave;
/// the chapter of the audit names them until it describes the checks of this program.
pub const NOT_COMPUTED: [&str; 16] = [
    "R_ECARTES",
    "R_INTERDITS",
    "R_CITATIONS",
    "R_RENVOIS",
    "R_FORMULES",
    "R_TABLEAUX",
    "R_MATRICE",
    "R_NON_RELUES",
    "P_TAILLES",
    "P_MARGES",
    "P_INSECABLES",
    "P_TEXTE",
    "P_LIGNE",
    "P_COULEURS",
    "P_NAVIGATION",
    "P_PAGES",
];

/// Each measure that the program computes, by its name.
pub fn measures(document: &Document, set_aside_terms: usize) -> BTreeMap<&'static str, String> {
    let decisions = decisions(document);
    let links: usize = decisions.iter().map(|decision| decision.links.len()).sum();
    let rows = |identifier| first_table(document, identifier).map_or(0, |table| table.rows.len());
    let references: Vec<_> = REFERENCES
        .iter()
        .flat_map(|section| tables(document, section))
        .flat_map(|table| &table.rows)
        .collect();
    let entries = document
        .sections()
        .flat_map(|section| &section.blocks)
        .filter(|block| matches!(block, Block::Entry(_)))
        .count();
    let chapters: Vec<String> = document
        .chapters
        .iter()
        .enumerate()
        .map(|(index, chapter)| format!("{:02} {}", index + 1, chapter.title))
        .collect();
    let returns = returns(&decisions);
    BTreeMap::from([
        ("CHAPITRES", chapters.join(CHAPTER_SEPARATOR)),
        ("TERMES", rows(TERMS).to_string()),
        ("ENTREES", (entries - decisions.len()).to_string()),
        ("DECISIONS", decisions.len().to_string()),
        ("LIENS", links.to_string()),
        ("REFERENCES", references.len().to_string()),
        (
            "RELUES",
            references
                .iter()
                .filter(|row| {
                    row.cells
                        .last()
                        .is_some_and(|cell| plain_text(cell).trim() == READ_IN_FULL)
                })
                .count()
                .to_string(),
        ),
        ("N_ECARTES", set_aside_terms.to_string()),
        ("RETOURS", returns.len().to_string()),
        (
            "LISTE_DES_RETOURS",
            returns
                .iter()
                .map(|(source, target)| format!("{source} vers {target}"))
                .collect::<Vec<_>>()
                .join(ITEM_SEPARATOR),
        ),
        (
            "PLUS_CREATRICES",
            ranked(&decisions, |decision| decision.links.len()),
        ),
        (
            "PLUS_RECEPTRICES",
            ranked(&decisions, |decision| {
                received(&decisions, &decision.identifier)
            }),
        ),
    ])
}

/// The links that go back to a decision already taken, in the order of the decisions.
fn returns<'decisions>(
    decisions: &'decisions [Decision<'_>],
) -> Vec<(&'decisions str, &'decisions str)> {
    let position = |identifier: &str| {
        decisions
            .iter()
            .position(|decision| decision.identifier == identifier)
    };
    let mut returns = Vec::new();
    for (index, decision) in decisions.iter().enumerate() {
        for (target, _) in &decision.links {
            if position(target).is_some_and(|target| target < index) {
                returns.push((decision.identifier.as_str(), target.as_str()));
            }
        }
    }
    returns
}

/// How many decisions link to this one.
fn received(decisions: &[Decision<'_>], identifier: &str) -> usize {
    decisions
        .iter()
        .filter(|decision| {
            decision
                .links
                .iter()
                .any(|(target, _)| target == identifier)
        })
        .count()
}

/// The decisions with the highest values, ties with the last included,
/// from the highest down, then in the order of the decisions: `D2, 5 liens ; D4, 4 liens`.
fn ranked(decisions: &[Decision<'_>], value: impl Fn(&Decision<'_>) -> usize) -> String {
    let mut values: Vec<usize> = decisions.iter().map(&value).collect();
    values.sort_unstable_by(|left, right| right.cmp(left));
    let Some(&threshold) = values.get(RANKED - 1).or(values.last()) else {
        return String::new();
    };
    let mut chosen: Vec<(usize, usize)> = decisions
        .iter()
        .enumerate()
        .map(|(index, decision)| (value(decision), index))
        .filter(|(value, _)| *value >= threshold)
        .collect();
    chosen.sort_by(|left, right| right.0.cmp(&left.0).then(left.1.cmp(&right.1)));
    chosen
        .iter()
        .map(|(value, index)| format!("{}, {value} liens", decisions[*index].identifier))
        .collect::<Vec<_>>()
        .join(ITEM_SEPARATOR)
}

/// Whether each decision reaches every other one by following the links.
pub fn strongly_connected(decisions: &[Decision<'_>]) -> bool {
    let reaches_all = |forward: bool| {
        let mut reached = vec![false; decisions.len()];
        let mut stack = vec![0];
        while let Some(index) = stack.pop() {
            if std::mem::replace(&mut reached[index], true) {
                continue;
            }
            for (other, decision) in decisions.iter().enumerate() {
                let linked = if forward {
                    decisions[index]
                        .links
                        .iter()
                        .any(|(target, _)| *target == decision.identifier)
                } else {
                    decision
                        .links
                        .iter()
                        .any(|(target, _)| *target == decisions[index].identifier)
                };
                if linked && !reached[other] {
                    stack.push(other);
                }
            }
        }
        reached.iter().all(|reached| *reached)
    };
    decisions.is_empty() || (reaches_all(true) && reaches_all(false))
}
