//! What the edition requires before it produces anything: the content of the document,
//! read into a model that knows nothing of the format it was written in.

use std::fmt;

/// Reads the content of the document.
pub trait ForReadingContent {
    /// The whole document, or the first place where the content cannot be read.
    fn read(&self) -> Result<Document, ReadingError>;
}

/// Where a piece of the content is written.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Place {
    /// The file, as the reader names it.
    pub file: String,
    /// The line in that file, from 1; 0 for the whole file.
    pub line: usize,
}

/// `file:line`, as the GNU Coding Standards write the place of an error:
/// <https://www.gnu.org/prep/standards/html_node/Errors.html>
impl fmt::Display for Place {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}:{}", self.file, self.line)
    }
}

/// A place where the content cannot be read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReadingError {
    pub place: Place,
    pub message: String,
}

impl fmt::Display for ReadingError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}: {}", self.place, self.message)
    }
}

impl std::error::Error for ReadingError {}

/// The document: a cover, the sections that every page recalls, chapters,
/// and the figures that the chapters call.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Document {
    pub cover: Vec<Rubric>,
    pub navigation: Vec<NavigationEntry>,
    pub chapters: Vec<Chapter>,
    /// Every figure of the content, called or not, in the order of their names.
    pub figures: Vec<Figure>,
}

impl Document {
    /// Every section, in the order of the document.
    pub fn sections(&self) -> impl Iterator<Item = &Section> {
        self.chapters.iter().flat_map(|chapter| &chapter.sections)
    }
}

/// A named text: a line of the cover, or a rubric of an entry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rubric {
    pub name: String,
    pub text: Vec<Inline>,
    pub place: Place,
}

/// A section that every page recalls, and the label that recalls it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NavigationEntry {
    pub section: String,
    pub label: String,
    pub place: Place,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Chapter {
    pub title: String,
    pub description: Vec<Inline>,
    pub place: Place,
    pub sections: Vec<Section>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Section {
    /// The name that cross-references use; unique in the document.
    pub identifier: String,
    pub title: String,
    pub subtitle: Vec<Inline>,
    pub place: Place,
    pub blocks: Vec<Block>,
}

/// A figure: its data, which each edition draws in its own way, and its caption.
#[derive(Clone, Debug, PartialEq)]
pub struct Figure {
    /// The name that a call uses; unique in the document.
    pub name: String,
    pub caption: Vec<Inline>,
    /// The place of the caption.
    pub caption_place: Place,
    pub data: FigureData,
    /// The place of the data: a whole file.
    pub data_place: Place,
}

/// The data of a figure: texts and numbers, in lists and records.
#[derive(Clone, Debug, PartialEq)]
pub enum FigureData {
    Text(Vec<Inline>),
    Number(f64),
    List(Vec<Self>),
    /// Named fields, in the order of their names.
    Record(Vec<(String, Self)>),
}

/// A piece of text inside a line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Inline {
    Text(String),
    Strong(Vec<Self>),
    Emphasis(Vec<Self>),
    /// What is written as is in a repository: a path, the name of a package, a keyword.
    Code(String),
    /// A formula, in the notation of the content: LaTeX.
    Formula(String),
    /// A reference to a section, by its identifier.
    CrossReference(String),
    /// An address on the web, written as is.
    Link(String),
    /// A value that the edition measures, by its name: the document does not write it.
    Measure(String),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Block {
    Paragraph {
        text: Vec<Inline>,
        place: Place,
    },
    List(Vec<ListItem>),
    Table(Table),
    Entry(Entry),
    /// A call of a figure, by its name.
    Figure {
        name: String,
        place: Place,
    },
    /// Formulas on lines of their own, one per line, in LaTeX; `&=` marks the alignment.
    DisplayFormula(Vec<String>),
    Framed {
        title: Vec<Inline>,
        place: Place,
        blocks: Vec<Self>,
    },
    Tree(Tree),
    /// Blocks that the edition computes from the rest of the document, by the name of the computation.
    Generated {
        name: String,
        place: Place,
    },
    /// The outline of the document, which each edition draws from the chapters.
    Outline,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListItem {
    /// Its number, or nothing in a list without numbers.
    pub number: Option<u32>,
    pub text: Vec<Inline>,
    pub place: Place,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Table {
    /// The share of the width that each column takes.
    pub widths: Vec<f64>,
    pub header: Row,
    pub rows: Vec<Row>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub cells: Vec<Vec<Inline>>,
    pub place: Place,
}

/// An entry of the nomenclature or a decision: a title, a verdict, rubrics.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub title: Vec<Inline>,
    /// Its place in the tree of the repository; empty when it has none.
    pub path: Vec<Inline>,
    pub verdict: String,
    pub rubrics: Vec<Rubric>,
    /// The place of its title.
    pub place: Place,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tree {
    pub caption: String,
    pub lines: Vec<TreeLine>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TreeLine {
    /// 0 for the root.
    pub depth: usize,
    pub name: String,
    pub comment: Vec<Inline>,
    pub strong: bool,
    pub place: Place,
}
