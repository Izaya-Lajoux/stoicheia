//! The edition in Markdown: the only package that knows its syntax.
//! It follows CommonMark, with the tables and the formulas of GitHub Flavored Markdown:
//! <https://spec.commonmark.org/0.31.2/>, <https://github.github.com/gfm/>,
//! <https://docs.github.com/en/get-started/writing-on-github/working-with-advanced-formatting/writing-mathematical-expressions>.

use edition_driven_port_for_writing_edition::{
    Block, Document, Entry, FigureData, ForWritingEdition, Inline, Table, Target, Text, Tree,
    WritingError,
};
use std::io::Write as _;

/// What separates the links of the navigation, and the number of a chapter from its title.
const SEPARATOR: &str = " · ";
/// The mark of a cross-reference, before the number of its section.
const SECTION_MARK: &str = "§";

/// Writes the document in Markdown, on the standard output.
#[derive(Clone, Copy, Debug, Default)]
pub struct Markdown;

impl ForWritingEdition for Markdown {
    fn write(&self, document: &Document) -> Result<(), WritingError> {
        std::io::stdout()
            .lock()
            .write_all(render(document).as_bytes())
            .map_err(|error| WritingError {
                reason: error.to_string(),
            })
    }
}

/// The whole document: blocks separated by a blank line, and one final newline.
pub fn render(document: &Document) -> String {
    let mut blocks: Vec<String> = Vec::new();
    for (index, rubric) in document.cover.iter().enumerate() {
        // The first line of the cover is the title of the document.
        let text = inline(&rubric.text);
        blocks.push(if index == 0 {
            format!("# {text}")
        } else {
            text
        });
    }
    let navigation = document
        .navigation
        .iter()
        .map(|(target, label)| format!("[{}](#{})", escape(label), target.identifier))
        .collect::<Vec<_>>()
        .join(SEPARATOR);
    if !navigation.is_empty() {
        blocks.push(navigation.clone());
    }
    for chapter in &document.chapters {
        blocks.push("---".to_owned());
        blocks.push(format!(
            "## {:02}{SEPARATOR}{}",
            chapter.number,
            escape(&chapter.title)
        ));
        blocks.push(inline(&chapter.description));
        for section in &chapter.sections {
            blocks.push(format!(
                "<a id=\"{}\"></a>\n\n### {} {}",
                section.target.identifier,
                section.target.number,
                escape(&section.target.title)
            ));
            blocks.push(format!("*{}*", inline(&section.subtitle)));
            for block in &section.blocks {
                blocks.push(self::block(block, document));
            }
        }
    }
    let mut output = blocks
        .into_iter()
        .filter(|block| !block.trim().is_empty())
        .collect::<Vec<_>>()
        .join("\n\n");
    output.push('\n');
    output
}

fn block(block: &Block, document: &Document) -> String {
    match block {
        Block::Paragraph(text) => inline(text),
        Block::List(items) => items
            .iter()
            .map(|item| match item.number {
                Some(number) => format!("{number}. {}", inline(&item.text)),
                None => format!("- {}", inline(&item.text)),
            })
            .collect::<Vec<_>>()
            .join("\n"),
        Block::Table(table) => self::table(table),
        Block::Entry(entry) => self::entry(entry),
        Block::Figure(figure) => {
            let mut lines = vec![format!("*{}*", inline(&figure.caption)), String::new()];
            figure_lines(&figure.data, &mut lines);
            lines.join("\n")
        }
        Block::DisplayFormula(formulas) => formulas
            .iter()
            .map(|formula| format!("$$\n{}\n$$", formula.replace("&=", "=")))
            .collect::<Vec<_>>()
            .join("\n\n"),
        Block::Framed { title, blocks } => {
            let mut lines = vec![format!("> **{}**", inline(title))];
            for inner in blocks {
                lines.push(">".to_owned());
                lines.extend(
                    self::block(inner, document)
                        .lines()
                        .map(|line| format!("> {line}").trim_end().to_owned()),
                );
            }
            lines.join("\n")
        }
        Block::Tree(tree) => self::tree(tree),
        Block::Outline => document
            .chapters
            .iter()
            .flat_map(|chapter| {
                std::iter::once(format!(
                    "- **{:02}{SEPARATOR}{}**",
                    chapter.number,
                    escape(&chapter.title)
                ))
                .chain(
                    chapter
                        .sections
                        .iter()
                        .map(|section| format!("  - {}", link(&section.target))),
                )
            })
            .collect::<Vec<_>>()
            .join("\n"),
    }
}

/// A table of GitHub Flavored Markdown: the header, its delimiter row, then the rows.
fn table(table: &Table) -> String {
    let row = |cells: &[Text]| {
        let cells: Vec<String> = cells
            .iter()
            .map(|cell| inline(cell).replace('|', "\\|"))
            .collect();
        format!("| {} |", cells.join(" | "))
    };
    let mut lines = vec![row(&table.header)];
    lines.push(format!("|{}", " --- |".repeat(table.header.len())));
    lines.extend(table.rows.iter().map(|cells| row(cells)));
    lines.join("\n")
}

fn entry(entry: &Entry) -> String {
    let path = if entry.path.is_empty() {
        String::new()
    } else {
        format!("{}{SEPARATOR}", inline(&entry.path))
    };
    let rubrics: Vec<String> = entry
        .rubrics
        .iter()
        .map(|rubric| format!("- **{}** — {}", escape(&rubric.name), inline(&rubric.text)))
        .collect();
    format!(
        "#### {}\n\n{path}*{}*\n\n{}",
        inline(&entry.title),
        escape(&entry.verdict),
        rubrics.join("\n")
    )
}

/// The data of a figure, as a list of its texts and numbers, in their order:
/// this edition does not draw, so it gives what the drawing shows, and nothing more.
fn figure_lines(data: &FigureData, lines: &mut Vec<String>) {
    match data {
        FigureData::Text(text) => lines.push(format!("- {}", inline(text))),
        FigureData::Number(number) => lines.push(format!("- {number}")),
        FigureData::List(values) => values.iter().for_each(|value| figure_lines(value, lines)),
        FigureData::Record(fields) => fields
            .iter()
            .for_each(|(_, value)| figure_lines(value, lines)),
    }
}

/// A tree as nested lists: two spaces per level, the names as code.
fn tree(tree: &Tree) -> String {
    let mut lines = vec![format!("*{}*", escape(&tree.caption)), String::new()];
    for line in &tree.lines {
        let name = code(&line.name);
        let name = if line.strong {
            format!("**{name}**")
        } else {
            name
        };
        let comment = if line.comment.is_empty() {
            String::new()
        } else {
            format!(" — {}", inline(&line.comment))
        };
        lines.push(format!("{}- {name}{comment}", "  ".repeat(line.depth)));
    }
    lines.join("\n")
}

fn link(target: &Target) -> String {
    format!(
        "[{} {}](#{})",
        target.number,
        escape(&target.title),
        target.identifier
    )
}

fn inline(text: &[Inline]) -> String {
    let mut output = String::new();
    for piece in text {
        match piece {
            Inline::Text(value) => output.push_str(&escape(value)),
            Inline::Strong(inner) => output.push_str(&format!("**{}**", inline(inner))),
            Inline::Emphasis(inner) => output.push_str(&format!("*{}*", inline(inner))),
            Inline::Code(value) => output.push_str(&code(value)),
            Inline::Formula(value) => output.push_str(&format!("${}$", value.trim())),
            Inline::CrossReference(target) => output.push_str(&format!(
                "[{SECTION_MARK} {}](#{})",
                target.number, target.identifier
            )),
            Inline::Link(address) => output.push_str(&format!("<{address}>")),
        }
    }
    output
}

/// A code span, with a run of backticks longer than any inside it:
/// <https://spec.commonmark.org/0.31.2/#code-spans>
fn code(value: &str) -> String {
    let mut longest = 0;
    let mut run = 0;
    for character in value.chars() {
        run = if character == '`' { run + 1 } else { 0 };
        longest = longest.max(run);
    }
    let fence = "`".repeat(longest + 1);
    let padding = if value.starts_with('`') || value.ends_with('`') {
        " "
    } else {
        ""
    };
    format!("{fence}{padding}{value}{padding}{fence}")
}

/// The text with a backslash before each character that Markdown would read as a mark:
/// <https://spec.commonmark.org/0.31.2/#backslash-escapes>
fn escape(text: &str) -> String {
    let mut output = String::with_capacity(text.len());
    for character in text.chars() {
        if matches!(
            character,
            '\\' | '`' | '*' | '_' | '[' | ']' | '<' | '>' | '#' | '|' | '$'
        ) {
            output.push('\\');
        }
        output.push(character);
    }
    output
}

#[cfg(test)]
mod tests;
