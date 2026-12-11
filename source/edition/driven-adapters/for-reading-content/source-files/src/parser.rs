//! The directives: what each line starting with `@` adds to the document.

use crate::Line;
use crate::inline::inline;
use edition_driven_port_for_reading_content::{
    Block, Chapter, Document, Entry, ListItem, NavigationEntry, ReadingError, Row, Rubric, Section,
    Table, Tree, TreeLine,
};

/// What an entry writes for its place in the tree when it has none.
const NO_PATH: &str = "—";
/// The pieces that draw the depth of a line in a drawn tree; each one is a level.
const TREE_LEVELS: [&str; 4] = ["│   ", "    ", "├── ", "└── "];
/// What opens a block of code, which the document never holds.
const CODE_FENCE: &str = "```";

pub fn parse(lines: &[Line]) -> Result<Document, ReadingError> {
    let mut document = Document::default();
    // The tree of the repository, written once and shown wherever `@tree` asks for it.
    let mut full_tree: &[Line] = &[];
    let mut index = 0;
    while index < lines.len() {
        let line = &lines[index];
        let text = line.text.as_str();
        if text.starts_with("@cover") {
            let (body, end) = until(lines, index, "@endcover")?;
            document.cover.extend(rubrics(body));
            index = end;
        } else if let Some(rest) = text.strip_prefix("@navigation ") {
            let [section, label] = fields(line, rest, false)?;
            document.navigation.push(NavigationEntry {
                section,
                label,
                place: line.place.clone(),
            });
        } else if let Some(rest) = text.strip_prefix("@chapter ") {
            let [title, description] = fields(line, rest, true)?;
            document.chapters.push(Chapter {
                title,
                description: inline(&description),
                place: line.place.clone(),
                sections: Vec::new(),
            });
        } else if text.starts_with("@fulltree") {
            let (body, end) = until(lines, index, "@endfulltree")?;
            full_tree = body;
            index = end;
        } else if let Some(rest) = text.strip_prefix("@page ") {
            let [identifier, chapter_title, title, subtitle] = fields(line, rest, true)?;
            let chapter = document
                .chapters
                .last_mut()
                .ok_or_else(|| line.error("a section before any chapter"))?;
            if chapter.title != chapter_title {
                return Err(line.error(format!(
                    "the section names the chapter `{chapter_title}`, but it stands in `{}`",
                    chapter.title
                )));
            }
            chapter.sections.push(Section {
                identifier,
                title,
                subtitle: inline(&subtitle),
                place: line.place.clone(),
                blocks: Vec::new(),
            });
        } else if let Some(rest) = text.strip_prefix("@cols") {
            let (table, end) = table(lines, index, rest)?;
            blocks(&mut document, line)?.push(Block::Table(table));
            index = end;
        } else if let Some(rest) = text.strip_prefix("@entry ") {
            let [title, path, verdict] = fields(line, rest, false)?;
            let (body, end) = until(lines, index, "@endentry")?;
            blocks(&mut document, line)?.push(Block::Entry(Entry {
                title: inline(&title),
                path: if path == NO_PATH {
                    Vec::new()
                } else {
                    inline(&path)
                },
                verdict,
                rubrics: rubrics(body),
                place: line.place.clone(),
            }));
            index = end;
        } else if let Some(rest) = text.strip_prefix("@figure ") {
            let name = rest
                .split_whitespace()
                .next()
                .unwrap_or_default()
                .to_owned();
            let (_, end) = until(lines, index, "@endfigure")?;
            blocks(&mut document, line)?.push(Block::Figure {
                name,
                place: line.place.clone(),
            });
            index = end;
        } else if text.starts_with("@math") {
            let (body, end) = until(lines, index, "@endmath")?;
            let formulas = body.iter().map(|line| line.text.clone()).collect();
            blocks(&mut document, line)?.push(Block::DisplayFormula(formulas));
            index = end;
        } else if let Some(rest) = text.strip_prefix("@box ") {
            let (body, end) = until(lines, index, "@end")?;
            blocks(&mut document, line)?.push(Block::Framed {
                title: inline(rest.trim()),
                place: line.place.clone(),
                blocks: text_blocks(body)?,
            });
            index = end;
        } else if let Some(rest) = text.strip_prefix("@tree[") {
            blocks(&mut document, line)?.push(Block::Tree(Tree {
                caption: caption(line, rest)?,
                lines: indented_tree(full_tree),
            }));
        } else if let Some(rest) = text.strip_prefix("@rawtree[") {
            let (body, end) = until(lines, index, "@endtree")?;
            blocks(&mut document, line)?.push(Block::Tree(Tree {
                caption: caption(line, rest)?,
                lines: drawn_tree(body),
            }));
            index = end;
        } else if let Some(rest) = text.strip_prefix("@generated ") {
            let name = rest
                .split_whitespace()
                .next()
                .unwrap_or_default()
                .to_owned();
            blocks(&mut document, line)?.push(Block::Generated {
                name,
                place: line.place.clone(),
            });
        } else if text.starts_with("@toc") {
            blocks(&mut document, line)?.push(Block::Outline);
        } else if text.starts_with('@') {
            return Err(line.error("unknown directive"));
        } else {
            let mut end = index;
            while end + 1 < lines.len() && !lines[end + 1].text.starts_with('@') {
                end += 1;
            }
            // Text before the first section belongs to no section: it is a note for the writer.
            let blocks = text_blocks(&lines[index..=end])?;
            if let Some(section) = current_section(&mut document) {
                section.blocks.extend(blocks);
            }
            index = end;
        }
        index += 1;
    }
    Ok(document)
}

fn current_section(document: &mut Document) -> Option<&mut Section> {
    document.chapters.last_mut()?.sections.last_mut()
}

/// The blocks of the section that the line stands in.
fn blocks<'document>(
    document: &'document mut Document,
    line: &Line,
) -> Result<&'document mut Vec<Block>, ReadingError> {
    current_section(document)
        .map(|section| &mut section.blocks)
        .ok_or_else(|| line.error("a block before any section"))
}

/// The lines after `start`, up to the one that starts with `closing`, and the index of that one.
fn until<'lines>(
    lines: &'lines [Line],
    start: usize,
    closing: &str,
) -> Result<(&'lines [Line], usize), ReadingError> {
    let end = (start + 1..lines.len())
        .find(|&index| lines[index].text.starts_with(closing))
        .ok_or_else(|| lines[start].error(format!("no `{closing}` closes this directive")))?;
    Ok((&lines[start + 1..end], end))
}

/// The fields that `|` separates. When the last one is free, it keeps the `|` that it holds.
fn fields<const COUNT: usize>(
    line: &Line,
    text: &str,
    last_is_free: bool,
) -> Result<[String; COUNT], ReadingError> {
    let found: Vec<String> = if last_is_free {
        text.splitn(COUNT, '|')
            .map(|field| field.trim().to_owned())
            .collect()
    } else {
        text.split('|')
            .map(|field| field.trim().to_owned())
            .collect()
    };
    found.try_into().map_err(|found: Vec<String>| {
        line.error(format!(
            "expected {COUNT} fields separated by `|`, found {}",
            found.len()
        ))
    })
}

/// One rubric per line: a name, `|`, a text.
fn rubrics(lines: &[Line]) -> Vec<Rubric> {
    lines
        .iter()
        .filter(|line| !line.text.trim().is_empty())
        .map(|line| {
            let (name, text) = line.text.split_once('|').unwrap_or((&line.text, ""));
            Rubric {
                name: name.trim().to_owned(),
                text: inline(text.trim()),
                place: line.place.clone(),
            }
        })
        .collect()
}

/// The widths that follow `@cols`, then the rows: the lines that start with `|`. The first row is the header.
fn table(lines: &[Line], start: usize, widths: &str) -> Result<(Table, usize), ReadingError> {
    let line = &lines[start];
    let widths = widths
        .split_whitespace()
        .map(|width| {
            width
                .parse::<f64>()
                .map_err(|error| line.error(format!("`{width}` is not a width: {error}")))
        })
        .collect::<Result<Vec<_>, _>>()?;
    let mut rows = Vec::new();
    let mut end = start;
    while end + 1 < lines.len() && lines[end + 1].text.starts_with('|') {
        end += 1;
        let row = &lines[end];
        let cells: Vec<_> = row
            .text
            .trim()
            .trim_matches('|')
            .split('|')
            .map(|cell| inline(cell.trim()))
            .collect();
        if cells.len() != widths.len() {
            return Err(row.error(format!(
                "the row has {} cells, the table has {} columns",
                cells.len(),
                widths.len()
            )));
        }
        rows.push(Row {
            cells,
            place: row.place.clone(),
        });
    }
    if rows.is_empty() {
        return Err(line.error("a table without a header"));
    }
    let header = rows.remove(0);
    Ok((
        Table {
            widths,
            header,
            rows,
        },
        end,
    ))
}

/// Lines of text: one paragraph per line; lines of a list that follow each other make one list.
fn text_blocks(lines: &[Line]) -> Result<Vec<Block>, ReadingError> {
    let mut blocks = Vec::new();
    let mut in_list = false;
    for line in lines {
        let text = line.text.as_str();
        // The opening of a fenced code block in CommonMark: https://spec.commonmark.org/0.31.2/#fenced-code-blocks
        if text.trim_start().starts_with(CODE_FENCE) {
            return Err(line.error("a block of code: the document holds no code"));
        }
        let item = numbered(text)
            .map(|(number, text)| (Some(number), text))
            .or_else(|| text.strip_prefix("- ").map(|text| (None, text)));
        if let Some((number, text)) = item {
            if !in_list {
                blocks.push(Block::List(Vec::new()));
                in_list = true;
            }
            if let Some(Block::List(items)) = blocks.last_mut() {
                items.push(ListItem {
                    number,
                    text: inline(text),
                    place: line.place.clone(),
                });
            }
            continue;
        }
        in_list = false;
        if !text.trim().is_empty() {
            blocks.push(Block::Paragraph {
                text: inline(text),
                place: line.place.clone(),
            });
        }
    }
    Ok(blocks)
}

/// The number and the text of a line written `<number>. <text>`.
fn numbered(text: &str) -> Option<(u32, &str)> {
    let digits = text.bytes().take_while(u8::is_ascii_digit).count();
    let rest = text[digits..].strip_prefix(". ")?;
    Some((text[..digits].parse().ok()?, rest))
}

fn caption(line: &Line, rest: &str) -> Result<String, ReadingError> {
    rest.split_once(']')
        .map(|(caption, _)| caption.to_owned())
        .ok_or_else(|| line.error("no `]` closes the caption"))
}

/// A tree written with two spaces per level; what follows `#` is the comment.
fn indented_tree(lines: &[Line]) -> Vec<TreeLine> {
    lines
        .iter()
        .filter(|line| !line.text.trim().is_empty())
        .map(|line| {
            let text = line.text.as_str();
            let depth = (text.len() - text.trim_start_matches(' ').len()) / 2;
            let (name, comment) = text.trim().split_once('#').unwrap_or((text.trim(), ""));
            TreeLine {
                depth,
                name: name.trim().to_owned(),
                // The root shows no comment.
                comment: if depth == 0 {
                    Vec::new()
                } else {
                    inline(comment.trim())
                },
                strong: false,
                place: line.place.clone(),
            }
        })
        .collect()
}

/// A tree drawn with box characters; a leading `+` marks a strong line.
fn drawn_tree(lines: &[Line]) -> Vec<TreeLine> {
    lines
        .iter()
        .filter(|line| !line.text.trim().is_empty())
        .map(|line| {
            let strong = line.text.starts_with('+');
            let mut rest = line.text.strip_prefix('+').unwrap_or(&line.text);
            let mut depth = 0;
            while let Some(after) = TREE_LEVELS
                .iter()
                .find_map(|level| rest.strip_prefix(level))
            {
                rest = after;
                depth += 1;
            }
            let (name, comment) = rest.split_once('#').unwrap_or((rest, ""));
            TreeLine {
                depth,
                name: name.trim().to_owned(),
                comment: inline(comment.trim()),
                strong,
                place: line.place.clone(),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use edition_driven_port_for_reading_content::{Inline, Place};

    fn lines(text: &str) -> Vec<Line> {
        text.lines()
            .enumerate()
            .map(|(index, text)| Line {
                place: Place {
                    file: "test.source".to_owned(),
                    line: index + 1,
                },
                text: text.to_owned(),
            })
            .collect()
    }

    const OPENING: &str = "@chapter One | About one.\n@page first | One | First | Its subtitle\n";

    #[test]
    fn a_section_holds_the_blocks_that_follow_it() {
        let source = format!(
            "{OPENING}A paragraph.\n\n1. one\n2. two\n\n@cols 0.5 0.5\n| A | B |\n| c | d |\n"
        );
        let document = parse(&lines(&source)).expect("the source is right");
        let section = &document.chapters[0].sections[0];
        assert_eq!(section.identifier, "first");
        assert_eq!(section.blocks.len(), 3);
        assert!(matches!(&section.blocks[1], Block::List(items) if items[1].number == Some(2)));
        assert!(matches!(&section.blocks[2], Block::Table(table) if table.rows.len() == 1));
        assert!(matches!(&section.blocks[0], Block::Paragraph { place, .. } if place.line == 3));
    }

    #[test]
    fn a_drawn_tree_gives_the_depth_of_each_line() {
        let source = format!(
            "{OPENING}@rawtree[A tree]\nroot/\n├── a/  # first\n│   └── b\n+└── c\n@endtree\n"
        );
        let document = parse(&lines(&source)).expect("the source is right");
        let Block::Tree(tree) = &document.chapters[0].sections[0].blocks[0] else {
            panic!("the block is a tree");
        };
        let depths: Vec<_> = tree.lines.iter().map(|line| line.depth).collect();
        assert_eq!(depths, vec![0, 1, 2, 1]);
        assert_eq!(
            tree.lines[1].comment,
            vec![Inline::Text("first".to_owned())]
        );
        assert!(tree.lines[3].strong);
    }

    #[test]
    fn an_unknown_directive_is_an_error_that_names_its_line() {
        let error =
            parse(&lines(&format!("{OPENING}@nothing\n"))).expect_err("the directive is unknown");
        assert_eq!(error.to_string(), "test.source:3: unknown directive");
    }

    #[test]
    fn a_row_with_a_wrong_number_of_cells_is_an_error() {
        let error = parse(&lines(&format!(
            "{OPENING}@cols 0.5 0.5\n| A | B |\n| c |\n"
        )))
        .expect_err("the row is short");
        assert_eq!(error.place.line, 5);
    }

    #[test]
    fn a_section_that_names_another_chapter_is_an_error() {
        let error = parse(&lines(
            "@chapter One | About.\n@page first | Two | First | Subtitle\n",
        ))
        .expect_err("the chapter is wrong");
        assert_eq!(error.place.line, 2);
    }

    #[test]
    fn a_block_of_code_is_an_error_that_names_its_line() {
        let error = parse(&lines(&format!("{OPENING}Text.\n```\ncargo build\n```\n")))
            .expect_err("the document holds no code");
        assert_eq!(
            error.to_string(),
            "test.source:4: a block of code: the document holds no code"
        );
    }

    #[test]
    fn each_row_of_a_table_keeps_its_line() {
        let source = format!("{OPENING}@cols 0.5 0.5\n| A | B |\n| c | d |\n| e | f |\n");
        let document = parse(&lines(&source)).expect("the source is right");
        let Block::Table(table) = &document.chapters[0].sections[0].blocks[0] else {
            panic!("the block is a table");
        };
        let rows: Vec<_> = table.rows.iter().map(|row| row.place.line).collect();
        assert_eq!((table.header.place.line, rows), (4, vec![5, 6]));
    }
}
