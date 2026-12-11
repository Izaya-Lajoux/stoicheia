//! A writer that keeps the document it receives, for the test to read.

use edition_driven_port_for_writing_edition::{Document, ForWritingEdition, WritingError};
use std::cell::RefCell;

/// Keeps the last document written.
#[derive(Debug, Default)]
pub struct KeptEdition(pub RefCell<Option<Document>>);

impl ForWritingEdition for KeptEdition {
    fn write(&self, document: &Document) -> Result<(), WritingError> {
        self.0.replace(Some(document.clone()));
        Ok(())
    }
}
