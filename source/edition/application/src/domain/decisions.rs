//! The decisions, read in their entries: what the computed blocks start from.
//! The matrix of the decisions and the list of their defaults are written nowhere by hand:
//! an edition computes them from these entries.

use super::plain_text;
use super::words::words;
use edition_driven_port_for_reading_content::{Block, Document, Place};
use edition_driving_port_for_inspecting_content::Breach;

/// What separates the identifier of a decision from its title: `D1 · L’unité de déploiement`.
const TITLE_SEPARATOR: &str = " · ";
/// What the verdict of a decision starts with, before its default choice.
const DEFAULT: &str = "par défaut : ";
/// The rubric that names the decisions which receive a problem that this one creates.
const INDUCED_PROBLEMS: &str = "Problèmes induits";
/// The computed blocks that an edition knows how to compute.
pub const GENERATED: [&str; 2] = ["carte", "defauts"];

/// A decision, as its entry gives it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Decision<'document> {
    pub identifier: String,
    pub title: String,
    pub default: &'document str,
    /// The decisions that receive a problem that this one creates, in the order of the text,
    /// each with the place of the rubric that names it.
    pub links: Vec<(String, &'document Place)>,
    pub place: &'document Place,
}

/// An identifier of a decision: `D` and a number.
fn is_identifier(word: &str) -> bool {
    word.strip_prefix('D').is_some_and(|number| {
        !number.is_empty() && number.bytes().all(|byte| byte.is_ascii_digit())
    })
}

/// Every entry whose title starts with an identifier of a decision, in the order of the document.
pub fn decisions(document: &Document) -> Vec<Decision<'_>> {
    let mut decisions = Vec::new();
    for section in document.sections() {
        for block in &section.blocks {
            let Block::Entry(entry) = block else { continue };
            let title = plain_text(&entry.title);
            let Some((identifier, rest)) = title.split_once(TITLE_SEPARATOR) else {
                continue;
            };
            if !is_identifier(identifier) {
                continue;
            }
            let mut links: Vec<(String, &Place)> = Vec::new();
            for rubric in entry
                .rubrics
                .iter()
                .filter(|rubric| rubric.name == INDUCED_PROBLEMS)
            {
                for (_, word) in words(&plain_text(&rubric.text)) {
                    if is_identifier(word)
                        && word != identifier
                        && !links.iter().any(|(link, _)| link == word)
                    {
                        links.push((word.to_owned(), &rubric.place));
                    }
                }
            }
            decisions.push(Decision {
                identifier: identifier.to_owned(),
                title: rest.to_owned(),
                default: entry.verdict.strip_prefix(DEFAULT).unwrap_or_default(),
                links,
                place: &entry.place,
            });
        }
    }
    decisions
}

/// What the decisions break: a decision without its default choice, a link to no decision.
pub fn findings(document: &Document, found: &mut impl FnMut(&Place, Breach)) {
    let decisions = decisions(document);
    for decision in &decisions {
        if decision.default.trim().is_empty() {
            found(
                decision.place,
                Breach::DecisionWithoutDefault {
                    identifier: decision.identifier.clone(),
                },
            );
        }
        for (link, place) in &decision.links {
            if !decisions.iter().any(|other| &other.identifier == link) {
                found(
                    place,
                    Breach::UnknownDecision {
                        target: link.clone(),
                    },
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_identifier_of_a_decision_is_d_and_a_number() {
        assert!(is_identifier("D13"));
        assert!(!is_identifier("D"));
        assert!(!is_identifier("Da"));
        assert!(!is_identifier("R1"));
    }
}
