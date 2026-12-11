//! The edition: reads the content of the document, tells what it holds,
//! where it breaks a rule of the document and what it lost, and has it written.

mod domain;

use edition_driven_port_for_reading_content::{Document, ForReadingContent};
use edition_driven_port_for_writing_edition::ForWritingEdition;
use edition_driving_port_for_inspecting_content::{
    Comparison, ContentUnreadable, ForInspectingContent, Inspection, Item,
};
use edition_driving_port_for_producing_edition::{ForProducingEdition, ProductionFailure};

/// Inspects the content that a reader gives, and has a writer write it.
pub struct Edition<Reader, Writer = ()> {
    reader: Reader,
    writer: Writer,
}

impl<Reader> Edition<Reader> {
    /// An edition that only inspects.
    pub const fn new(reader: Reader) -> Self {
        Self { reader, writer: () }
    }
}

impl<Reader, Writer> Edition<Reader, Writer> {
    pub const fn with_writer(reader: Reader, writer: Writer) -> Self {
        Self { reader, writer }
    }

    /// The writer, once the edition is done with it.
    pub fn into_writer(self) -> Writer {
        self.writer
    }
}

impl<Reader: ForReadingContent, Writer> Edition<Reader, Writer> {
    fn document(&self) -> Result<Document, ContentUnreadable> {
        self.reader.read().map_err(|error| ContentUnreadable {
            reason: error.to_string(),
        })
    }
}

impl<Reader: ForReadingContent, Writer> ForInspectingContent for Edition<Reader, Writer> {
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

impl<Reader: ForReadingContent, Writer: ForWritingEdition> ForProducingEdition
    for Edition<Reader, Writer>
{
    fn produce(&self) -> Result<(), ProductionFailure> {
        let failure = |reasons| ProductionFailure { reasons };
        let document = self
            .document()
            .map_err(|unreadable| failure(vec![unreadable.reason]))?;
        let edition = domain::edition(&document).map_err(failure)?;
        self.writer
            .write(&edition)
            .map_err(|error| failure(vec![error.reason]))
    }
}
