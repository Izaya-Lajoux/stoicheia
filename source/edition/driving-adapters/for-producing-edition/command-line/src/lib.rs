//! The command line that produces the document: `stoicheia produce`,
//! the edition on the standard output, the reasons of a failure on the standard error.

use clap::Parser;
use edition_driving_port_for_producing_edition::ForProducingEdition;
use std::process::ExitCode;

/// The verb that this adapter answers, before its own arguments.
pub const VERB: &str = "produce";

#[derive(Parser)]
#[command(
    name = "stoicheia produce",
    about = "Writes the document on the standard output, in the format of the edition."
)]
struct Command {}

/// Runs the verb with the arguments that follow it.
/// The exit code is 0 when the whole document is written; 1 when it cannot be,
/// with one line per reason on the standard error; 2 for a wrong argument.
pub fn run(
    edition: &impl ForProducingEdition,
    arguments: impl IntoIterator<Item = String>,
) -> ExitCode {
    let arguments = std::iter::once(format!("stoicheia {VERB}")).chain(arguments);
    match Command::try_parse_from(arguments) {
        Ok(Command {}) => match edition.produce() {
            Ok(()) => ExitCode::SUCCESS,
            Err(failure) => {
                for reason in &failure.reasons {
                    eprintln!("error: {reason}");
                }
                ExitCode::FAILURE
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
