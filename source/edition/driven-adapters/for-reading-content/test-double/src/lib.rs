//! A content that the test chooses.

use edition_driven_port_for_reading_content::{Document, ForReadingContent, ReadingError};

/// Reads the document, or fails with the error, as constructed.
#[derive(Clone, Debug)]
pub struct FixedContent(pub Result<Document, ReadingError>);

impl ForReadingContent for FixedContent {
    fn read(&self) -> Result<Document, ReadingError> {
        self.0.clone()
    }
}
