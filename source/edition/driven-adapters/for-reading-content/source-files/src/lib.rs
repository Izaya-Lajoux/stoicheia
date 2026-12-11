//! The content as files of a directory: the only package that knows their format.
//! The files `*.source` are read in the order of their names; a line starting with `@` is a directive.
//! The figures live in their own directory: see `figures`.

mod figures;
mod inline;
mod parser;

use edition_driven_port_for_reading_content::{Document, ForReadingContent, Place, ReadingError};
use std::path::PathBuf;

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
}

impl SourceFiles {
    pub fn new(directory: impl Into<PathBuf>) -> Self {
        Self {
            directory: directory.into(),
        }
    }

    /// The lines of every file.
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
                lines.push(Line {
                    place: Place {
                        file: file.clone(),
                        line: index + 1,
                    },
                    text: text.to_owned(),
                });
            }
        }
        Ok(lines)
    }
}

impl ForReadingContent for SourceFiles {
    fn read(&self) -> Result<Document, ReadingError> {
        let mut document = parser::parse(&self.lines()?)?;
        document.figures = figures::figures(&self.directory)?;
        Ok(document)
    }
}
