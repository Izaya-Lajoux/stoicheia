//! What the edition requires to produce a file: a writer, which receives the document resolved.
//! Every number, cross-reference, measure and computed block is already resolved:
//! a writer only decides how each element looks in its format.

use std::fmt;

/// Writes the document in one format.
pub trait ForWritingEdition {
    fn write(&self, document: &Document) -> Result<(), WritingError>;
}

/// The writer cannot write the document: it names what it cannot render, or why.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WritingError {
    pub reason: String,
}

impl fmt::Display for WritingError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.reason)
    }
}

impl std::error::Error for WritingError {}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Document {
    pub cover: Vec<Rubric>,
    /// The sections that every chapter recalls, with their labels.
    pub navigation: Vec<(Target, String)>,
    pub chapters: Vec<Chapter>,
}

/// A text, as pieces.
pub type Text = Vec<Inline>;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rubric {
    pub name: String,
    pub text: Text,
}

/// A section that something points to: its identifier, its number and its title.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Target {
    pub identifier: String,
    /// `2.3` for the third section of the second chapter.
    pub number: String,
    pub title: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Inline {
    Text(String),
    Strong(Text),
    Emphasis(Text),
    Code(String),
    /// A formula, in LaTeX.
    Formula(String),
    CrossReference(Target),
    /// An address on the web.
    Link(String),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Chapter {
    /// From 1.
    pub number: usize,
    pub title: String,
    pub description: Text,
    pub sections: Vec<Section>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Section {
    pub target: Target,
    pub subtitle: Text,
    pub blocks: Vec<Block>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Block {
    Paragraph(Text),
    List(Vec<ListItem>),
    Table(Table),
    Entry(Entry),
    Figure(Figure),
    /// Formulas on lines of their own, one per line, in LaTeX; `&=` marks the alignment.
    DisplayFormula(Vec<String>),
    Framed {
        title: Text,
        blocks: Vec<Self>,
    },
    Tree(Tree),
    /// The outline of the document: its chapters and their sections.
    Outline,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListItem {
    /// Its number, or nothing in a list without numbers.
    pub number: Option<u32>,
    pub text: Text,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Table {
    /// The share of the width that each column takes.
    pub widths: Vec<f64>,
    pub header: Vec<Text>,
    pub rows: Vec<Vec<Text>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub title: Text,
    /// Its place in the tree of the repository; empty when it has none.
    pub path: Text,
    pub verdict: String,
    pub rubrics: Vec<Rubric>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Figure {
    pub name: String,
    pub caption: Text,
    pub data: FigureData,
}

/// The data of a figure: texts and numbers, in lists and records.
#[derive(Clone, Debug, PartialEq)]
pub enum FigureData {
    Text(Text),
    Number(f64),
    List(Vec<Self>),
    /// Named fields, in the order of their names.
    Record(Vec<(String, Self)>),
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
    pub comment: Text,
    pub strong: bool,
}
