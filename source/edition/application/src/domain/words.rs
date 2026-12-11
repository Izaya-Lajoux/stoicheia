//! Finding a written form in a text: a word, an expression, or a piece of a word.

/// A written form to look for. `?` makes the character before it optional,
/// as in a regular expression: `doubles? de test` is `double de test` or `doubles de test`.
#[derive(Clone, Copy, Debug)]
pub struct Form {
    pub written: &'static str,
    /// It starts a word: no character of a word stands before it.
    pub starts_a_word: bool,
    /// It ends a word: no character of a word stands after it.
    pub ends_a_word: bool,
}

/// A form found anywhere, even inside a word.
pub const fn piece(written: &'static str) -> Form {
    Form {
        written,
        starts_a_word: false,
        ends_a_word: false,
    }
}

/// A form found at the start of a word.
pub const fn start(written: &'static str) -> Form {
    Form {
        starts_a_word: true,
        ..piece(written)
    }
}

/// A form found as a whole word.
pub const fn word(written: &'static str) -> Form {
    Form {
        ends_a_word: true,
        ..start(written)
    }
}

/// A character of a word, as `\w` of a regular expression reads it.
/// <https://www.unicode.org/reports/tr18/#word>
pub fn in_a_word(character: char) -> bool {
    character.is_alphanumeric() || character == '_'
}

impl Form {
    /// Each spelling that the form allows.
    fn spellings(self) -> Vec<String> {
        let mut spellings = vec![String::new()];
        let mut characters = self.written.chars().peekable();
        while let Some(character) = characters.next() {
            if characters.next_if_eq(&'?').is_some() {
                let without = spellings.clone();
                for spelling in &mut spellings {
                    spelling.push(character);
                }
                spellings.extend(without);
            } else {
                for spelling in &mut spellings {
                    spelling.push(character);
                }
            }
        }
        spellings
    }

    /// Where each spelling of the form stands in the text, as byte ranges, in the order of the text.
    pub fn find(self, text: &str) -> Vec<std::ops::Range<usize>> {
        let mut found = Vec::new();
        for spelling in self.spellings() {
            for (start, _) in text.match_indices(spelling.as_str()) {
                let end = start + spelling.len();
                let before = text[..start].chars().next_back();
                let after = text[end..].chars().next();
                if (!self.starts_a_word || !before.is_some_and(in_a_word))
                    && (!self.ends_a_word || !after.is_some_and(in_a_word))
                {
                    found.push(start..end);
                }
            }
        }
        found.sort_by_key(|range| range.start);
        found
    }
}

/// The words of the text: the longest runs of characters of a word, with their byte ranges.
pub fn words(text: &str) -> impl Iterator<Item = (std::ops::Range<usize>, &str)> {
    let mut start = None;
    let mut runs = Vec::new();
    for (index, character) in text
        .char_indices()
        .chain(std::iter::once((text.len(), ' ')))
    {
        match (start, in_a_word(character)) {
            (None, true) => start = Some(index),
            (Some(first), false) => {
                runs.push((first..index, &text[first..index]));
                start = None;
            }
            _ => {}
        }
    }
    runs.into_iter()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_question_mark_makes_the_character_before_it_optional() {
        let mut spellings = piece("crates? tierces?").spellings();
        spellings.sort();
        assert_eq!(
            spellings,
            [
                "crate tierce",
                "crate tierces",
                "crates tierce",
                "crates tierces"
            ]
        );
    }

    #[test]
    fn a_whole_word_is_not_found_inside_another() {
        assert_eq!(word("jeu").find("un jeu, des enjeux"), vec![3..6]);
        assert_eq!(start("ibid").find("ibidem"), vec![0..4]);
        assert_eq!(piece("candidat").find("candidate"), vec![0..8]);
    }

    #[test]
    fn the_words_are_the_runs_of_letters_and_digits() {
        let found: Vec<_> = words("Le port, R0 à R10.").map(|(_, word)| word).collect();
        assert_eq!(found, ["Le", "port", "R0", "à", "R10"]);
    }
}
