//! The edition: reads the content of the document, and tells what it holds,
//! where it breaks a rule of the document, and what it lost.

mod domain;

use edition_driven_port_for_reading_content::{Document, ForReadingContent};
use edition_driving_port_for_inspecting_content::{
    Comparison, ContentUnreadable, ForInspectingContent, Inspection, Item,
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

impl<Reader: ForReadingContent> Edition<Reader> {
    fn document(&self) -> Result<Document, ContentUnreadable> {
        self.reader.read().map_err(|error| ContentUnreadable {
            reason: error.to_string(),
        })
    }
}

impl<Reader: ForReadingContent> ForInspectingContent for Edition<Reader> {
    fn inspect(&self) -> Result<Inspection, ContentUnreadable> {
        let document = self.document()?;
        Ok(Inspection {
            counts: domain::counts(&document),
            findings: domain::findings(&document),
        })
    }

    fn inventory(&self) -> Result<Vec<Item>, ContentUnreadable> {
        Ok(domain::inventory(&self.document()?))
    }

    fn compare(&self, recorded: &[Item]) -> Result<Comparison, ContentUnreadable> {
        Ok(domain::compare(recorded, &self.inventory()?))
    }
}
