//! What the edition provides before any file is produced: what the content holds,
//! and where it contradicts itself.

use std::fmt;

/// Inspects the content of the document.
pub trait ForInspectingContent {
    /// The counts and the findings, or the reason why the content cannot be read.
    fn inspect(&self) -> Result<Inspection, ContentUnreadable>;
}

/// The content cannot be read, so nothing can be said of it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ContentUnreadable {
    pub reason: String,
}

impl fmt::Display for ContentUnreadable {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.reason)
    }
}

impl std::error::Error for ContentUnreadable {}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Inspection {
    pub counts: Counts,
    /// Empty when the content is consistent.
    pub findings: Vec<Finding>,
}

/// How many of each thing the content holds.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Counts {
    pub chapters: usize,
    pub sections: usize,
    pub tables: usize,
    pub entries: usize,
    pub figures: usize,
    pub display_formulas: usize,
    pub inline_formulas: usize,
    pub cross_references: usize,
    /// Rows of the table of terms.
    pub terms: usize,
    /// Rows of the tables of references.
    pub references: usize,
    /// References that their last cell marks as read again in full.
    pub references_read_in_full: usize,
}

/// A place where the content contradicts itself.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Finding {
    /// Two sections carry the same identifier.
    DuplicateSection { identifier: String },
    /// A cross-reference names a section that does not exist.
    UnknownCrossReference {
        /// The section that holds the reference, or the chapter when a description holds it.
        location: String,
        target: String,
    },
}

impl fmt::Display for Finding {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DuplicateSection { identifier } => {
                write!(formatter, "two sections are named `{identifier}`")
            }
            Self::UnknownCrossReference { location, target } => {
                write!(
                    formatter,
                    "{location}: cross-reference to `{target}`, which names no section"
                )
            }
        }
    }
}
