//! The edition, with the content of the directory `content/`, behind its command line.

use edition_application::Edition;
use edition_driven_adapter_for_reading_content_source_files::{SourceFiles, Variant};
use std::process::ExitCode;

/// Where the content lives, from the directory that the command runs in: the root of the repository.
const CONTENT: &str = "content";

fn main() -> ExitCode {
    let edition = Edition::new(SourceFiles::new(CONTENT, Variant::Text));
    // The verb comes first, in place of the name of the binary.
    edition_driving_adapter_for_inspecting_content_command_line::run(
        &edition,
        std::env::args().skip(1),
    )
}
