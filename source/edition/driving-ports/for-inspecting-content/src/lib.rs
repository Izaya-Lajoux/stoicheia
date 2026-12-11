//! What the edition provides before any file is produced: what the content holds,
//! where it breaks a rule of the document, and what it lost since an inventory.

use std::fmt;

/// Inspects the content of the document.
pub trait ForInspectingContent {
    /// The counts and the findings, or the reason why the content cannot be read.
    fn inspect(&self) -> Result<Inspection, ContentUnreadable>;

    /// What the content holds that a change must not lose: its terms, rows and sentences,
    /// in the order of the document.
    fn inventory(&self) -> Result<Vec<Item>, ContentUnreadable>;

    /// What the content lost and gained since the inventory recorded.
    fn compare(&self, recorded: &[Item]) -> Result<Comparison, ContentUnreadable>;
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
    /// Empty when the content follows every rule.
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

/// Where a finding stands in the content.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Place {
    pub file: String,
    /// From 1.
    pub line: usize,
}

/// `file:line`, as the GNU Coding Standards write the place of an error:
/// <https://www.gnu.org/prep/standards/html_node/Errors.html>
impl fmt::Display for Place {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}:{}", self.file, self.line)
    }
}

/// A place where the content breaks a rule of the document.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
    pub place: Place,
    pub breach: Breach,
}

impl fmt::Display for Finding {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}: {}", self.place, self.breach)
    }
}

/// The rule that a finding breaks, and what breaks it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Breach {
    /// Two sections carry the same identifier; the place is that of the second.
    DuplicateSection { identifier: String },
    /// A cross-reference names a section that does not exist.
    UnknownCrossReference { target: String },
    /// A word of a particular project, in a document that stays generic.
    ExcludedWord { word: String },
    /// An abbreviation, where the document writes every word in full.
    Abbreviation { abbreviation: String },
    /// A mark that tells who wrote or proposed a line.
    MarkOfOrigin { mark: String },
    /// A word that addresses the reader in the second person.
    AddressToTheReader { word: String },
    /// A word in capitals outside the closed list of the document.
    Capitals { word: String },
    /// A term that the table of terms sets aside, used outside a quotation.
    SetAsideTerm { term: String },
    /// A reference that no line of the text cites.
    UncitedReference { reference: String },
    /// A year outside any citation of a reference.
    YearWithoutReference { year: String },
    /// A call of a figure that the content does not hold.
    UnknownFigure { name: String },
    /// A figure that nothing calls; the place is that of its data.
    UncalledFigure { name: String },
    /// A block to compute that no edition knows how to compute.
    UnknownGenerated { name: String },
    /// A decision whose verdict does not give its default choice.
    DecisionWithoutDefault { identifier: String },
    /// A decision that names, among its induced problems, a decision that does not exist.
    UnknownDecision { target: String },
    /// A measure that the program neither computes nor knows.
    UnknownMeasure { name: String },
    /// The decisions no longer reach each other, as the map of the decisions states;
    /// the place is that of the map.
    DecisionsNotStronglyConnected,
}

impl fmt::Display for Breach {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DuplicateSection { identifier } => {
                write!(formatter, "a second section is named `{identifier}`")
            }
            Self::UnknownCrossReference { target } => {
                write!(
                    formatter,
                    "cross-reference to `{target}`, which names no section"
                )
            }
            Self::ExcludedWord { word } => {
                write!(formatter, "« {word} » belongs to a particular project")
            }
            Self::Abbreviation { abbreviation } => {
                write!(formatter, "« {abbreviation} » is an abbreviation")
            }
            Self::MarkOfOrigin { mark } => {
                write!(formatter, "« {mark} » marks who wrote the line")
            }
            Self::AddressToTheReader { word } => {
                write!(formatter, "« {word} » addresses the reader")
            }
            Self::Capitals { word } => {
                write!(
                    formatter,
                    "« {word} » is in capitals, outside the closed list"
                )
            }
            Self::SetAsideTerm { term } => {
                write!(formatter, "« {term} » is set aside by the table of terms")
            }
            Self::UncitedReference { reference } => {
                write!(formatter, "the reference « {reference} » is never cited")
            }
            Self::YearWithoutReference { year } => {
                write!(formatter, "the year {year} cites no reference")
            }
            Self::UnknownFigure { name } => {
                write!(
                    formatter,
                    "call of the figure `{name}`, which does not exist"
                )
            }
            Self::UncalledFigure { name } => {
                write!(formatter, "the figure `{name}` is never called")
            }
            Self::UnknownGenerated { name } => {
                write!(formatter, "no edition computes the block `{name}`")
            }
            Self::DecisionWithoutDefault { identifier } => {
                write!(
                    formatter,
                    "the verdict of {identifier} does not start with « par défaut : »"
                )
            }
            Self::UnknownMeasure { name } => {
                write!(formatter, "no measure is named `{name}`")
            }
            Self::DecisionsNotStronglyConnected => formatter.write_str(
                "the decisions no longer form one strongly connected graph, as the map states",
            ),
            Self::UnknownDecision { target } => {
                write!(
                    formatter,
                    "link to the decision {target}, which does not exist"
                )
            }
        }
    }
}

/// A thing of the content that a change must not lose.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Item {
    pub kind: ItemKind,
    /// The text, with its marks.
    pub text: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ItemKind {
    /// The title of a chapter, a section, an entry, a rubric, a framed block or a tree.
    Title,
    /// The first cell of a row of the table of terms.
    Term,
    /// A row of a table, a line of a tree, or a value of the data of a figure,
    /// its cells separated by ` | `.
    Row,
    /// A sentence of a paragraph, an item, a rubric, a subtitle, a description or a caption.
    Sentence,
    /// A line of a formula on lines of its own.
    Formula,
    /// A call of a figure, by its name.
    Figure,
    /// A block that the edition computes, by the name of the computation.
    Generated,
}

impl ItemKind {
    /// Every kind.
    pub const ALL: [Self; 7] = [
        Self::Title,
        Self::Term,
        Self::Row,
        Self::Sentence,
        Self::Formula,
        Self::Figure,
        Self::Generated,
    ];

    /// Its name, as a record writes it.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Title => "title",
            Self::Term => "term",
            Self::Row => "row",
            Self::Sentence => "sentence",
            Self::Formula => "formula",
            Self::Figure => "figure",
            Self::Generated => "generated",
        }
    }
}

/// What the content lost and gained since the inventory recorded, each in the order of its side.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Comparison {
    /// What the record holds and the content no longer does.
    pub lost: Vec<Item>,
    /// What the content holds and the record does not.
    pub added: Vec<Item>,
}

impl Comparison {
    /// The content holds what the record holds, no more, no less.
    pub const fn is_unchanged(&self) -> bool {
        self.lost.is_empty() && self.added.is_empty()
    }
}
