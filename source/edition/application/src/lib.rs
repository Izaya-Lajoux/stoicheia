//! The edition: reads the content of the document, and tells what it holds and where it contradicts itself.

mod domain;

use edition_driven_port_for_reading_content::ForReadingContent;
use edition_driving_port_for_inspecting_content::{
    ContentUnreadable, ForInspectingContent, Inspection,
};

/// Inspects the content that a reader gives.
pub struct Edition<Reader> {
    reader: Reader,
}

impl<Reader> Edition<Reader> {
    pub const fn new(reader: Reader) -> Self {
        Self { reader }
    }
}

impl<Reader: ForReadingContent> ForInspectingContent for Edition<Reader> {
    fn inspect(&self) -> Result<Inspection, ContentUnreadable> {
        let document = self.reader.read().map_err(|error| ContentUnreadable {
            reason: error.to_string(),
        })?;
        Ok(Inspection {
            counts: domain::counts(&document),
            findings: domain::findings(&document),
        })
    }
}
