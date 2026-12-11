//! The edition, with the content of the directory `content/` and a writer of Markdown,
//! behind its command line: `produce` writes the document, the other verbs inspect its content.

use edition_application::Edition;
use edition_driven_adapter_for_reading_content_source_files::SourceFiles;
use edition_driven_adapter_for_writing_edition_markdown::Markdown;
use edition_driving_adapter_for_producing_edition_command_line as producing;
use std::process::ExitCode;

/// Where the content lives, from the directory that the command runs in: the root of the repository.
const CONTENT: &str = "content";

fn main() -> ExitCode {
    let edition = Edition::with_writer(SourceFiles::new(CONTENT), Markdown);
    // The verb comes first, in place of the name of the binary.
    let mut arguments = std::env::args().skip(1).peekable();
    if arguments.next_if(|verb| verb == producing::VERB).is_some() {
        producing::run(&edition, arguments)
    } else {
        edition_driving_adapter_for_inspecting_content_command_line::run(&edition, arguments)
    }
}
