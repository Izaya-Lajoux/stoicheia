//! The figures: in the directory `figures/`, the data of each one in `<name>.json`
//! and its caption, one line, in `<name>.legende`.

use crate::inline::inline;
use edition_driven_port_for_reading_content::{Figure, FigureData, Place, ReadingError};
use std::path::Path;

/// The directory of the figures, inside the directory of the content.
pub const DIRECTORY: &str = "figures";
const DATA: &str = "json";
const CAPTION: &str = "legende";

/// Every figure of the directory, in the order of their names; none when the directory is missing.
pub fn figures(content: &Path) -> Result<Vec<Figure>, ReadingError> {
    let directory = content.join(DIRECTORY);
    if !directory.is_dir() {
        return Ok(Vec::new());
    }
    let mut names = Vec::new();
    let mut captions = Vec::new();
    for entry in std::fs::read_dir(&directory).map_err(|error| whole(DIRECTORY, &error))? {
        let path = entry.map_err(|error| whole(DIRECTORY, &error))?.path();
        let name = path
            .file_stem()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        match path.extension().and_then(|extension| extension.to_str()) {
            Some(DATA) => names.push(name),
            Some(CAPTION) => captions.push(name),
            _ => {}
        }
    }
    names.sort();
    if let Some(alone) = captions.iter().find(|caption| !names.contains(caption)) {
        return Err(whole(
            &file(alone, CAPTION),
            "a caption without the data of its figure",
        ));
    }
    names.iter().map(|name| figure(&directory, name)).collect()
}

fn figure(directory: &Path, name: &str) -> Result<Figure, ReadingError> {
    let data_file = file(name, DATA);
    let caption_file = file(name, CAPTION);
    let read = |extension: &str, file: &str| {
        std::fs::read_to_string(directory.join(format!("{name}.{extension}")))
            .map_err(|error| whole(file, &error))
    };
    let caption = read(CAPTION, &caption_file)?;
    let mut lines = caption.lines();
    let first = lines.next().unwrap_or_default();
    if first.trim().is_empty() || lines.any(|line| !line.trim().is_empty()) {
        return Err(whole(&caption_file, "a caption is one line of text"));
    }
    let value: serde_json::Value =
        serde_json::from_str(&read(DATA, &data_file)?).map_err(|error| ReadingError {
            place: Place {
                file: data_file.clone(),
                line: error.line(),
            },
            message: error.to_string(),
        })?;
    Ok(Figure {
        name: name.to_owned(),
        caption: inline(first.trim()),
        caption_place: Place {
            file: caption_file,
            line: 1,
        },
        data: data(&value).map_err(|message| whole(&data_file, message))?,
        data_place: Place {
            file: data_file,
            line: 0,
        },
    })
}

/// The value, with the marks of each text read: a figure writes its formulas as the text does.
fn data(value: &serde_json::Value) -> Result<FigureData, String> {
    use serde_json::Value;
    Ok(match value {
        Value::String(text) => FigureData::Text(inline(text)),
        Value::Number(number) => FigureData::Number(
            number
                .as_f64()
                .ok_or_else(|| format!("{number} is not a number of 64 bits"))?,
        ),
        Value::Array(values) => {
            FigureData::List(values.iter().map(data).collect::<Result<_, _>>()?)
        }
        Value::Object(fields) => FigureData::Record(
            fields
                .iter()
                .map(|(name, value)| Ok((name.clone(), data(value)?)))
                .collect::<Result<_, String>>()?,
        ),
        // The figures hold neither; an edition would not know how to draw them.
        Value::Bool(_) | Value::Null => {
            return Err(format!("{value}: a figure holds texts and numbers"));
        }
    })
}

/// The name of a file of the figures, as the content names it.
fn file(name: &str, extension: &str) -> String {
    format!("{DIRECTORY}/{name}.{extension}")
}

fn whole(file: &str, reason: impl ToString) -> ReadingError {
    ReadingError {
        place: Place {
            file: file.to_owned(),
            line: 0,
        },
        message: reason.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use edition_driven_port_for_reading_content::Inline;

    #[test]
    fn a_text_of_the_data_has_its_marks_read() {
        let value = serde_json::json!({"b": [1, "$x$"], "a": "texte"});
        assert_eq!(
            data(&value),
            Ok(FigureData::Record(vec![
                (
                    "a".to_owned(),
                    FigureData::Text(vec![Inline::Text("texte".to_owned())])
                ),
                (
                    "b".to_owned(),
                    FigureData::List(vec![
                        FigureData::Number(1.0),
                        FigureData::Text(vec![Inline::Formula("x".to_owned())]),
                    ])
                ),
            ]))
        );
    }

    #[test]
    fn a_value_that_no_edition_draws_is_an_error() {
        assert!(data(&serde_json::json!([true])).is_err());
    }
}
