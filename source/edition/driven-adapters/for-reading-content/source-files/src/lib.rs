//! The content as files of a directory: the only package that knows their format.
//! The files `*.source` are read in the order of their names; a line starting with `@` is a directive.

mod inline;
mod parser;

use edition_driven_port_for_reading_content::{Document, ForReadingContent, Place, ReadingError};
use std::path::PathBuf;

/// Which of the lines marked `@edition <mark>:` the reader keeps; it drops those of the other mark.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Variant {
    /// The lines marked `texte`: the edition without pages.
    Text,
    /// The lines marked `mise-en-page`: the edition with pages.
    Layout,
}

impl Variant {
    const fn mark(self) -> &'static str {
        match self {
            Self::Text => "texte",
            Self::Layout => "mise-en-page",
        }
    }
}

const MARKS: [&str; 2] = [Variant::Text.mark(), Variant::Layout.mark()];

/// A line of a file, with the place it comes from.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Line {
    place: Place,
    text: String,
}

impl Line {
    fn error(&self, message: impl Into<String>) -> ReadingError {
        ReadingError {
            place: self.place.clone(),
            message: message.into(),
        }
    }
}

/// The files `*.source` of a directory.
#[derive(Clone, Debug)]
pub struct SourceFiles {
    directory: PathBuf,
    variant: Variant,
}

impl SourceFiles {
    pub fn new(directory: impl Into<PathBuf>, variant: Variant) -> Self {
        Self {
            directory: directory.into(),
            variant,
        }
    }

    /// The lines of every file, without those that belong to the other variant.
    fn lines(&self) -> Result<Vec<Line>, ReadingError> {
        let whole = |path: &std::path::Path, error: std::io::Error| ReadingError {
            place: Place {
                file: path.display().to_string(),
                line: 0,
            },
            message: error.to_string(),
        };
        let mut files = Vec::new();
        for entry in
            std::fs::read_dir(&self.directory).map_err(|error| whole(&self.directory, error))?
        {
            let path = entry.map_err(|error| whole(&self.directory, error))?.path();
            if path
                .extension()
                .is_some_and(|extension| extension == "source")
            {
                files.push(path);
            }
        }
        files.sort();
        let mut lines = Vec::new();
        for path in files {
            let text = std::fs::read_to_string(&path).map_err(|error| whole(&path, error))?;
            let file = path
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned();
            for (index, text) in text.lines().enumerate() {
                let line = Line {
                    place: Place {
                        file: file.clone(),
                        line: index + 1,
                    },
                    text: text.to_owned(),
                };
                if let Some(kept) = self.keep(line)? {
                    lines.push(kept);
                }
            }
        }
        Ok(lines)
    }

    /// The line without its mark, or nothing when its mark is that of the other variant.
    fn keep(&self, line: Line) -> Result<Option<Line>, ReadingError> {
        let Some(marked) = line.text.strip_prefix("@edition ") else {
            return Ok(Some(line));
        };
        let Some((mark, rest)) = marked.split_once(": ") else {
            return Err(line.error("`@edition` expects `<mark>: <line>`"));
        };
        if !MARKS.contains(&mark) {
            return Err(line.error(format!(
                "unknown edition `{mark}`: expected one of {}",
                MARKS.join(", ")
            )));
        }
        Ok((mark == self.variant.mark()).then(|| Line {
            text: rest.to_owned(),
            ..line.clone()
        }))
    }
}

impl ForReadingContent for SourceFiles {
    fn read(&self) -> Result<Document, ReadingError> {
        parser::parse(&self.lines()?)
    }
}
