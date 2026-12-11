//! The rules that every line of the document follows, and the findings where a line breaks one.
//! Each list comes from the checks of the program that produced the document before this one;
//! `documentation/reference/content-checks.md` traces each of them.

use super::decisions::{self, GENERATED};
use super::measures;
use super::words::{Form, piece, start, word, words};
use super::{REFERENCES, Text, for_each_inline, plain_text, prose, tables, texts};
use edition_driven_port_for_reading_content::{Block, Document, Inline, Place};
use edition_driving_port_for_inspecting_content::{self as port, Breach, Finding};
use std::collections::BTreeSet;
use std::ops::Range;

/// The words of a particular project: the document stays generic.
const EXCLUDED_WORDS: [&str; 32] = [
    "khora",
    "khôra",
    "strate",
    "stratum",
    "strata",
    "agentivité",
    "agency",
    "phénomène",
    "phenomen",
    "coupleur",
    "coupler",
    "continuum",
    "joueur",
    "player",
    "monde",
    "world",
    "session",
    "moteur",
    "jeu",
    "jeux",
    "partie",
    "parties",
    "perspective",
    "capacité",
    "capacités",
    "séance",
    "chantier",
    "manière de jouer",
    "vue située",
    "révélation",
    "attribution du contrôle",
    "politique de temps",
];

/// The abbreviations: the document writes every word in full. Their case counts.
const ABBREVIATIONS: [Form; 18] = [
    start("et al."),
    start("s. d."),
    start("etc."),
    start("cf."),
    start("p. ?ex."),
    start("i.e."),
    start("e.g."),
    piece("N°"),
    word("vs"),
    start("ex."),
    // The questions of the sieve, by their number.
    word("Q1"),
    word("Q2"),
    word("Q3"),
    word("Q4"),
    word("Q5"),
    word("Q6"),
    word("idem"),
    start("ibid"),
];

/// The marks that told who wrote a line.
const MARKS_OF_ORIGIN: [&str; 4] = ["(T)", "(M)", "(C)", "(T*)"];

/// The words of the second person: the document never addresses its reader.
const SECOND_PERSON: [&str; 5] = ["tu", "ton", "ta", "tes", "toi"];

/// The words that may stand in capitals: the requirement words of BCP 14 (RFC 2119, RFC 8174),
/// their French translation, and the names of the bodies that publish standards.
const CAPITALS: [&str; 15] = [
    "DOIT", "NE", "PAS", "DEVRAIT", "PEUT", "MUST", "NOT", "SHOULD", "MAY", "RFC", "BCP", "ISO",
    "IEC", "IEEE", "NP",
];

/// The terms that the table of terms sets aside. Their case does not count.
pub(super) const SET_ASIDE_TERMS: [Form; 26] = [
    piece("pilotant"),
    piece("piloté"),
    piece("noyau partagé"),
    word("noyau"),
    piece("configurateur"),
    piece("doubles? de test"),
    piece("liaison"),
    piece("bancs? de test"),
    piece("couplage temporel"),
    piece("crates? tierces?"),
    piece("sous-domaine"),
    piece("espace de travail"),
    piece("snapshot"),
    piece("candidat"),
    piece("cas travaillé"),
    piece("lexique raisonné"),
    piece("glossaire de traduction"),
    piece("conception pilotée par le domaine"),
    piece("architecture en oignon"),
    piece("architecture propre"),
    piece("adaptations? réelles?"),
    piece("dépendances? externes?"),
    piece("hors patron"),
    piece("gabarits? purs?"),
    piece("modes? purs?"),
    piece("formes? étrangères?"),
];

/// The sections that name the terms set aside, to tell why.
const SECTIONS_OF_TERMS: [&str; 2] = ["table-des-termes", "termes-discutes"];

/// The column of a reference that copies the title of a work as it is written.
/// The program before this one exempted it from the capitals, and exempted this one title
/// from the abbreviations; the exemption now covers both.
const TITLE_COLUMN: usize = 1;

/// The months, which a year may follow without citing a reference.
const MONTHS: [&str; 12] = [
    "janvier",
    "février",
    "mars",
    "avril",
    "mai",
    "juin",
    "juillet",
    "août",
    "septembre",
    "octobre",
    "novembre",
    "décembre",
];

/// The words after which a year is a date, not a citation: « en 2017 », « depuis 2003 ».
const BEFORE_A_DATE: [&str; 11] = [
    "en", "de", "du", "pour", "à", "depuis", "puis", "et", "dès", "avant", "après",
];

/// What, standing just before a year, makes it a number rather than a date: « RFC 2119 ».
const BEFORE_A_NUMBER: [&str; 3] = ["RFC", "proposition", ":"];

/// The computed blocks that draw a figure: the map of the decisions draws its matrix.
const DRAWN_BY_GENERATED: [(&str, &str); 1] = [(MAP_OF_THE_DECISIONS, "decisions")];
/// The computed block that draws the links between the decisions, and that the content reads.
const MAP_OF_THE_DECISIONS: &str = "carte";

/// The bodies whose references are named by a number, not by an author and a year.
const NUMBERED_REFERENCES: [&str; 3] = ["ISO", "RFC", "BCP"];

pub fn findings(document: &Document) -> Vec<Finding> {
    let texts = texts(document);
    let mut findings = Vec::new();
    let mut found = |place: &Place, breach: Breach| {
        findings.push(Finding {
            place: port::Place {
                file: place.file.clone(),
                line: place.line,
            },
            breach,
        });
    };
    let mut identifiers = BTreeSet::new();
    for section in document.sections() {
        if !identifiers.insert(section.identifier.as_str()) {
            found(
                &section.place,
                Breach::DuplicateSection {
                    identifier: section.identifier.clone(),
                },
            );
        }
    }
    for entry in &document.navigation {
        if !identifiers.contains(entry.section.as_str()) {
            found(
                &entry.place,
                Breach::UnknownCrossReference {
                    target: entry.section.clone(),
                },
            );
        }
    }
    for text in &texts {
        for_each_inline(&text.inlines, &mut |inline| {
            if let Inline::CrossReference(target) = inline
                && !identifiers.contains(target.as_str())
            {
                found(
                    text.place,
                    Breach::UnknownCrossReference {
                        target: target.clone(),
                    },
                );
            }
        });
        for breach in words_of(text) {
            found(text.place, breach);
        }
    }
    citations(document, &texts, &mut found);
    figures(document, &mut found);
    decisions::findings(document, &mut found);
    let computed = measures::measures(document, SET_ASIDE_TERMS.len());
    for text in &texts {
        for_each_inline(&text.inlines, &mut |inline| {
            if let Inline::Measure(name) = inline
                && !computed.contains_key(name.as_str())
                && !measures::NOT_COMPUTED.contains(&name.as_str())
            {
                found(text.place, Breach::UnknownMeasure { name: name.clone() });
            }
        });
    }
    if !measures::strongly_connected(&decisions::decisions(document)) {
        for section in document.sections() {
            for_each_block(&section.blocks, &mut |block| {
                if let Block::Generated { name, place } = block
                    && name == MAP_OF_THE_DECISIONS
                {
                    found(place, Breach::DecisionsNotStronglyConnected);
                }
            });
        }
    }
    findings
}

/// Each call names a figure, and each figure is called, by a call or by the block that draws it.
/// Each block to compute is one that an edition computes.
fn figures(document: &Document, found: &mut impl FnMut(&Place, Breach)) {
    let mut called = BTreeSet::new();
    for section in document.sections() {
        for_each_block(&section.blocks, &mut |block| match block {
            Block::Figure { name, place } => {
                called.insert(name.as_str());
                if !document.figures.iter().any(|figure| &figure.name == name) {
                    found(place, Breach::UnknownFigure { name: name.clone() });
                }
            }
            Block::Generated { name, place } => {
                if !GENERATED.contains(&name.as_str()) {
                    found(place, Breach::UnknownGenerated { name: name.clone() });
                }
                if let Some((_, figure)) = DRAWN_BY_GENERATED
                    .iter()
                    .find(|(generated, _)| generated == name)
                {
                    called.insert(figure);
                }
            }
            _ => {}
        });
    }
    for figure in &document.figures {
        if !called.contains(figure.name.as_str()) {
            found(
                &figure.data_place,
                Breach::UncalledFigure {
                    name: figure.name.clone(),
                },
            );
        }
    }
}

/// Each block and the blocks inside it.
fn for_each_block<'block>(blocks: &'block [Block], visit: &mut dyn FnMut(&'block Block)) {
    for block in blocks {
        visit(block);
        if let Block::Framed { blocks: inner, .. } = block {
            for_each_block(inner, visit);
        }
    }
}

/// What the words of one text break.
fn words_of(text: &Text<'_>) -> Vec<Breach> {
    let prose = prose(&text.inlines);
    let lowercase = prose.to_lowercase();
    let mut breaches = Vec::new();
    for excluded in EXCLUDED_WORDS {
        for range in word(excluded).find(&lowercase) {
            breaches.push(Breach::ExcludedWord {
                word: lowercase[range].to_owned(),
            });
        }
    }
    for mark in MARKS_OF_ORIGIN {
        if prose.contains(mark) {
            breaches.push(Breach::MarkOfOrigin {
                mark: mark.to_owned(),
            });
        }
    }
    let title_of_a_work = text
        .section
        .is_some_and(|section| REFERENCES.contains(&section))
        && text.column == Some(TITLE_COLUMN);
    // A title of a work keeps its capitals and its abbreviations, as it is written:
    // « Ambiguity of Uppercase vs Lowercase in RFC 2119 Key Words ».
    if !title_of_a_work {
        for form in ABBREVIATIONS {
            for range in form.find(&prose) {
                breaches.push(Breach::Abbreviation {
                    abbreviation: prose[range].to_owned(),
                });
            }
        }
    }
    for (_, written) in words(&prose) {
        if SECOND_PERSON.contains(&written.to_lowercase().as_str()) {
            breaches.push(Breach::AddressToTheReader {
                word: written.to_owned(),
            });
        }
        if !title_of_a_work && in_capitals(written) && !CAPITALS.contains(&written) {
            breaches.push(Breach::Capitals {
                word: written.to_owned(),
            });
        }
    }
    if !text
        .section
        .is_some_and(|section| SECTIONS_OF_TERMS.contains(&section))
    {
        // A quotation names a term set aside to tell why: « … ».
        let unquoted = without_quotations(&lowercase);
        for form in SET_ASIDE_TERMS {
            for range in form.find(&unquoted) {
                breaches.push(Breach::SetAsideTerm {
                    term: unquoted[range].to_owned(),
                });
            }
        }
    }
    breaches
}

/// A word of two letters at least, each of them a capital. Digits do not count as letters.
fn in_capitals(written: &str) -> bool {
    let letters: Vec<char> = written.chars().filter(|c| c.is_alphabetic()).collect();
    letters.len() >= 2 && letters.iter().all(|letter| letter.is_uppercase())
}

/// The text with a space in place of each quotation between « and ».
fn without_quotations(text: &str) -> String {
    let mut result = String::with_capacity(text.len());
    let mut quoted = false;
    for character in text.chars() {
        match character {
            '«' => quoted = true,
            '»' if quoted => {
                quoted = false;
                result.push(' ');
            }
            _ if quoted => {}
            _ => result.push(character),
        }
    }
    result
}

/// Each reference is cited, and each year of the text belongs to the citation of a reference.
fn citations(document: &Document, texts: &[Text<'_>], found: &mut impl FnMut(&Place, Breach)) {
    let references: Vec<(String, &Place)> = REFERENCES
        .iter()
        .flat_map(|section| tables(document, section))
        .flat_map(|table| &table.rows)
        .filter_map(|row| {
            let marker = plain_text(row.cells.first()?).trim().to_owned();
            Some((marker, &row.place))
        })
        .collect();
    // The texts that cite, outside the references: their words, their place, whether each is a cell.
    let cited: Vec<(String, &Place, bool)> = texts
        .iter()
        .filter(|text| {
            !text
                .section
                .is_some_and(|section| REFERENCES.contains(&section))
        })
        .map(|text| (prose(&text.inlines), text.place, text.column.is_some()))
        .collect();
    let citations_of = |marker: &str| -> Vec<String> {
        match marker.rsplit_once(", ") {
            Some((author, year))
                if year.len() == 4
                    && year.bytes().all(|byte| byte.is_ascii_digit())
                    && !NUMBERED_REFERENCES
                        .iter()
                        .any(|body| marker.starts_with(body)) =>
            {
                vec![format!("{author}, {year}"), format!("{author} ({year}")]
            }
            _ => vec![marker.to_owned()],
        }
    };
    let mut spans: Vec<Vec<Range<usize>>> = vec![Vec::new(); cited.len()];
    for (marker, place) in &references {
        let mut is_cited = false;
        for citation in citations_of(marker) {
            for (index, (text, _, _)) in cited.iter().enumerate() {
                for (start, _) in text.match_indices(citation.as_str()) {
                    spans[index].push(start..start + citation.len());
                    is_cited = true;
                }
            }
        }
        if !is_cited {
            found(
                place,
                Breach::UncitedReference {
                    reference: marker.clone(),
                },
            );
        }
    }
    for (index, (text, place, is_a_cell)) in cited.iter().enumerate() {
        for year in years(text) {
            let cited_here = spans[index]
                .iter()
                .any(|span| span.start <= year.start && year.start < span.end);
            // A year alone in a cell is a value of the table: « 2017 ».
            let alone_in_a_cell = *is_a_cell && text.trim() == &text[year.clone()];
            if !cited_here && !alone_in_a_cell && !is_a_date(&text[..year.start]) {
                found(
                    place,
                    Breach::YearWithoutReference {
                        year: text[year].to_owned(),
                    },
                );
            }
        }
    }
}

/// The years of the text: four digits from 1900 to 2099, not part of a longer number,
/// a time, a decimal or a range.
fn years(text: &str) -> Vec<Range<usize>> {
    let bytes = text.as_bytes();
    let mut found = Vec::new();
    for (range, written) in words(text) {
        let candidate = written.len() == 4
            && written.bytes().all(|byte| byte.is_ascii_digit())
            && (written.starts_with("19") || written.starts_with("20"));
        let before = range.start.checked_sub(1).map(|index| bytes[index]);
        let after = bytes.get(range.end).copied();
        if candidate && !matches!(before, Some(b':' | b'.' | b'-')) && !matches!(after, Some(b'-'))
        {
            found.push(range);
        }
    }
    found
}

/// The text before a year makes it a date or a number, not a citation.
fn is_a_date(before: &str) -> bool {
    let Some(rest) = before.strip_suffix(' ') else {
        return BEFORE_A_NUMBER.iter().any(|mark| before.ends_with(mark));
    };
    let previous = words(rest)
        .last()
        .map(|(range, written)| (range, written.to_lowercase()));
    let after_a_word = previous.as_ref().is_some_and(|(range, written)| {
        range.end == rest.len()
            && (MONTHS.contains(&written.as_str()) || BEFORE_A_DATE.contains(&written.as_str()))
    });
    after_a_word || BEFORE_A_NUMBER.iter().any(|mark| rest.ends_with(mark))
}
