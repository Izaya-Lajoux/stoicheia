//! What the edition provides once the content is consistent: a file of the document,
//! in the format of the writer that the configurator chose.

use std::fmt;

/// Produces the document.
pub trait ForProducingEdition {
    /// Writes the whole document, or nothing and the reasons why not.
    fn produce(&self) -> Result<(), ProductionFailure>;
}

/// The edition cannot be produced. Each reason names what is missing:
/// an edition never renders less than the content, in silence.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProductionFailure {
    pub reasons: Vec<String>,
}

impl fmt::Display for ProductionFailure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.reasons.join("\n"))
    }
}

impl std::error::Error for ProductionFailure {}
