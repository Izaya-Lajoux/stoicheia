//! The marks inside a line: `code`, $formula$, **strong**, *emphasis*, [[cross-reference]],
//! <https://link> and {{MEASURE}}.

use edition_driven_port_for_reading_content::Inline;

/// Splits a line into its pieces. A mark that never closes stays text.
pub fn inline(source: &str) -> Vec<Inline> {
    let mut pieces = Vec::new();
    let mut text_start = 0;
    let mut position = 0;
    while position < source.len() {
        if let Some((piece, end)) = piece_at(source, position) {
            if text_start < position {
                pieces.push(Inline::Text(source[text_start..position].to_owned()));
            }
            pieces.push(piece);
            position = end;
            text_start = end;
        } else {
            position += source[position..].chars().next().map_or(1, char::len_utf8);
        }
    }
    if text_start < source.len() {
        pieces.push(Inline::Text(source[text_start..].to_owned()));
    }
    pieces
}

/// The marked piece that starts at the position, and where it ends.
fn piece_at(source: &str, position: usize) -> Option<(Inline, usize)> {
    let rest = &source[position..];
    if let Some(body) = rest.strip_prefix('`') {
        let (content, after) = enclosed(body, "`")?;
        return Some((Inline::Code(content.to_owned()), position + 1 + after));
    }
    if let Some(body) = rest.strip_prefix('$') {
        let (content, after) = enclosed(body, "$")?;
        return Some((Inline::Formula(content.to_owned()), position + 1 + after));
    }
    if let Some(body) = rest.strip_prefix("**")
        && let Some((content, after)) = enclosed(body, "**")
    {
        return Some((Inline::Strong(inline(content)), position + 2 + after));
    }
    if let Some(body) = rest.strip_prefix('*') {
        let (content, after) = enclosed(body, "*")?;
        return Some((Inline::Emphasis(inline(content)), position + 1 + after));
    }
    // An autolink of CommonMark, for the web alone: https://spec.commonmark.org/0.31.2/#autolinks
    if let Some(body) = rest.strip_prefix('<')
        && (body.starts_with("https://") || body.starts_with("http://"))
    {
        let length = body.find(['>', ' ', '<'])?;
        if body[length..].starts_with('>') {
            return Some((
                Inline::Link(body[..length].to_owned()),
                position + 1 + length + 1,
            ));
        }
    }
    if let Some(body) = rest.strip_prefix("{{") {
        let length = body
            .bytes()
            .take_while(|byte| byte.is_ascii_uppercase() || byte.is_ascii_digit() || *byte == b'_')
            .count();
        if length > 0 && body[length..].starts_with("}}") {
            return Some((
                Inline::Measure(body[..length].to_owned()),
                position + 2 + length + 2,
            ));
        }
    }
    if let Some(body) = rest.strip_prefix("[[") {
        let length = body
            .bytes()
            .take_while(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || *byte == b'-')
            .count();
        if length > 0 && body[length..].starts_with("]]") {
            return Some((
                Inline::CrossReference(body[..length].to_owned()),
                position + 2 + length + 2,
            ));
        }
    }
    None
}

/// What stands before the first closing mark, at least one character, and the offset after that mark.
fn enclosed<'body>(body: &'body str, closing: &str) -> Option<(&'body str, usize)> {
    let first = body.chars().next()?.len_utf8();
    let end = first + body[first..].find(closing)?;
    Some((&body[..end], end + closing.len()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(value: &str) -> Inline {
        Inline::Text(value.to_owned())
    }

    #[test]
    fn each_mark_gives_its_piece() {
        assert_eq!(
            inline("a `b` $c$ **d** *e* [[f-1]]."),
            vec![
                text("a "),
                Inline::Code("b".to_owned()),
                text(" "),
                Inline::Formula("c".to_owned()),
                text(" "),
                Inline::Strong(vec![text("d")]),
                text(" "),
                Inline::Emphasis(vec![text("e")]),
                text(" "),
                Inline::CrossReference("f-1".to_owned()),
                text("."),
            ]
        );
    }

    #[test]
    fn a_link_and_a_measure_give_their_pieces() {
        assert_eq!(
            inline("See <https://example.org/a>, {{R_COUNT}}."),
            vec![
                text("See "),
                Inline::Link("https://example.org/a".to_owned()),
                text(", "),
                Inline::Measure("R_COUNT".to_owned()),
                text("."),
            ]
        );
    }

    #[test]
    fn a_mark_inside_strong_is_read() {
        assert_eq!(
            inline("**a `b`**"),
            vec![Inline::Strong(vec![
                text("a "),
                Inline::Code("b".to_owned())
            ])]
        );
    }

    #[test]
    fn a_mark_that_never_closes_stays_text() {
        assert_eq!(inline("2 * 3 et [[A]]"), vec![text("2 * 3 et [[A]]")]);
    }

    #[test]
    fn a_star_inside_code_is_not_a_mark() {
        assert_eq!(inline("`a*b*c`"), vec![Inline::Code("a*b*c".to_owned())]);
    }
}
