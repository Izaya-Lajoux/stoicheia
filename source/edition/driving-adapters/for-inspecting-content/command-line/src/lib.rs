//! The command line of the edition: one verb, its result on the standard output, its exit code.

use clap::Parser;
use edition_driving_port_for_inspecting_content::{Counts, ForInspectingContent, Inspection};
use std::fmt::Write as _;
use std::process::ExitCode;

#[derive(Parser)]
#[command(name = "stoicheia", about = "Produces the document from its content.")]
enum Command {
    /// Counts what the content holds and lists where it contradicts itself.
    Inspect,
}

/// Runs the command that the arguments name, without the name of the binary.
/// The exit code is 0 when the content is consistent, 1 when it holds a finding,
/// 2 for a wrong argument or when the content cannot be read.
pub fn run(
    edition: &impl ForInspectingContent,
    arguments: impl IntoIterator<Item = String>,
) -> ExitCode {
    let arguments = std::iter::once("stoicheia".to_owned()).chain(arguments);
    match Command::try_parse_from(arguments) {
        Ok(Command::Inspect) => match edition.inspect() {
            Ok(inspection) => {
                print!("{}", render(&inspection));
                if inspection.findings.is_empty() {
                    ExitCode::SUCCESS
                } else {
                    ExitCode::FAILURE
                }
            }
            Err(unreadable) => {
                eprintln!("error: {unreadable}");
                ExitCode::from(2)
            }
        },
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
        let _ = writeln!(output, "finding: {finding}");
    }
    output
}

#[cfg(test)]
mod tests {
    use super::*;
    use edition_driving_port_for_inspecting_content::Finding;

    #[test]
    fn each_finding_has_its_line_after_the_counts() {
        let inspection = Inspection {
            counts: Counts {
                sections: 52,
                ..Counts::default()
            },
            findings: vec![Finding::DuplicateSection {
                identifier: "same".to_owned(),
            }],
        };
        let output = render(&inspection);
        assert!(output.contains("sections                    52\n"));
        assert!(
            output.ends_with(
                "findings                     1\nfinding: two sections are named `same`\n"
            )
        );
    }
}
