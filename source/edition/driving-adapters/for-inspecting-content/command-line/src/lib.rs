//! The command line of the edition: a verb, its result on the standard output, its exit code.

use clap::Parser;
use edition_driving_port_for_inspecting_content::{
    Comparison, ContentUnreadable, Counts, ForInspectingContent, Inspection, Item, ItemKind,
};
use std::fmt::Write as _;
use std::path::PathBuf;
use std::process::ExitCode;

#[derive(Parser)]
#[command(name = "stoicheia", about = "Produces the document from its content.")]
enum Command {
    /// Counts what the content holds and lists where it breaks a rule of the document.
    Inspect,
    /// Prints what a change of the content must not lose: one term, row or sentence per line.
    Inventory,
    /// Lists what the content lost and gained since the inventory that the file records.
    Compare {
        /// A file that `inventory` wrote.
        recorded: PathBuf,
    },
}

/// The exit code when the content or the file cannot be read, or for a wrong argument.
const UNREADABLE: u8 = 2;

/// Runs the command that the arguments name, without the name of the binary.
/// The exit code is 0 when the content follows every rule, or holds what the record holds;
/// 1 when it holds a finding, or differs from the record;
/// 2 for a wrong argument, or when the content or the record cannot be read.
pub fn run(
    edition: &impl ForInspectingContent,
    arguments: impl IntoIterator<Item = String>,
) -> ExitCode {
    let arguments = std::iter::once("stoicheia".to_owned()).chain(arguments);
    match Command::try_parse_from(arguments) {
        Ok(Command::Inspect) => answer(edition.inspect(), |inspection| {
            print!("{}", render(inspection));
            inspection.findings.is_empty()
        }),
        Ok(Command::Inventory) => answer(edition.inventory(), |items| {
            print!("{}", record(items));
            true
        }),
        Ok(Command::Compare { recorded }) => {
            let items = match std::fs::read_to_string(&recorded)
                .map_err(|error| error.to_string())
                .and_then(|text| read_record(&text))
            {
                Ok(items) => items,
                Err(reason) => {
                    eprintln!("error: {}: {reason}", recorded.display());
                    return ExitCode::from(UNREADABLE);
                }
            };
            answer(edition.compare(&items), |comparison| {
                print!("{}", render_comparison(comparison));
                comparison.is_unchanged()
            })
        }
        // clap prints the help on the standard output and a wrong argument on the standard error.
        Err(error) => {
            let _ = error.print();
            if error.use_stderr() {
                ExitCode::from(2)
            } else {
                ExitCode::SUCCESS
            }
        }
    }
}

/// Prints the result, or the reason why the content cannot be read.
/// The exit code is 0 when the result is right, 1 when it is not.
fn answer<Answer>(
    result: Result<Answer, ContentUnreadable>,
    show: impl FnOnce(&Answer) -> bool,
) -> ExitCode {
    match result {
        Ok(answer) => {
            if show(&answer) {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        Err(unreadable) => {
            eprintln!("error: {unreadable}");
            ExitCode::from(UNREADABLE)
        }
    }
}

/// One item per line: its kind, `: `, its text.
fn record(items: &[Item]) -> String {
    let mut output = String::new();
    for item in items {
        let _ = writeln!(output, "{}: {}", item.kind.name(), item.text);
    }
    output
}

/// The items of a record, or the first line that is not one, from 1.
fn read_record(text: &str) -> Result<Vec<Item>, String> {
    text.lines()
        .enumerate()
        .map(|(index, line)| {
            line.split_once(": ")
                .and_then(|(name, text)| {
                    let kind = ItemKind::ALL.into_iter().find(|kind| kind.name() == name)?;
                    Some(Item {
                        kind,
                        text: text.to_owned(),
                    })
                })
                .ok_or_else(|| format!("line {}: expected `<kind>: <text>`", index + 1))
        })
        .collect()
}

/// One line per item lost, then one per item added, each with its sign, then the totals.
fn render_comparison(comparison: &Comparison) -> String {
    let mut output = String::new();
    for (sign, items) in [("lost", &comparison.lost), ("added", &comparison.added)] {
        for item in items {
            let _ = writeln!(output, "{sign} {}: {}", item.kind.name(), item.text);
        }
    }
    let _ = writeln!(
        output,
        "{} lost, {} added",
        comparison.lost.len(),
        comparison.added.len()
    );
    output
}

/// One line per count, then one line per finding.
fn render(inspection: &Inspection) -> String {
    let Counts {
        chapters,
        sections,
        tables,
        entries,
        figures,
        display_formulas,
        inline_formulas,
        cross_references,
        terms,
        references,
        references_read_in_full,
    } = inspection.counts;
    let mut output = String::new();
    for (name, count) in [
        ("chapters", chapters),
        ("sections", sections),
        ("tables", tables),
        ("entries", entries),
        ("figures", figures),
        ("display formulas", display_formulas),
        ("inline formulas", inline_formulas),
        ("cross-references", cross_references),
        ("terms", terms),
        ("references", references),
        ("references read in full", references_read_in_full),
        ("findings", inspection.findings.len()),
    ] {
        let _ = writeln!(output, "{name:<24}{count:>6}");
    }
    for finding in &inspection.findings {
        let _ = writeln!(output, "{finding}");
    }
    output
}

#[cfg(test)]
mod tests {
    use super::*;
    use edition_driving_port_for_inspecting_content::{Breach, Finding, Place};

    #[test]
    fn each_finding_has_its_line_after_the_counts() {
        let inspection = Inspection {
            counts: Counts {
                sections: 52,
                ..Counts::default()
            },
            findings: vec![Finding {
                place: Place {
                    file: "chapter.source".to_owned(),
                    line: 7,
                },
                breach: Breach::DuplicateSection {
                    identifier: "same".to_owned(),
                },
            }],
        };
        let output = render(&inspection);
        assert!(output.contains("sections                    52\n"));
        assert!(output.ends_with(
            "findings                     1\nchapter.source:7: a second section is named `same`\n"
        ));
    }

    #[test]
    fn a_record_reads_back_the_items_that_it_wrote() {
        let items = vec![
            Item {
                kind: ItemKind::Term,
                text: "adapter".to_owned(),
            },
            Item {
                kind: ItemKind::Sentence,
                text: "Un port : un but.".to_owned(),
            },
        ];
        assert_eq!(read_record(&record(&items)), Ok(items));
        assert_eq!(
            read_record("term: a\nnothing\n"),
            Err("line 2: expected `<kind>: <text>`".to_owned())
        );
    }
}
