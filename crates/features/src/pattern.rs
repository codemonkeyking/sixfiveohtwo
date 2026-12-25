//! What the text of a step has to look like.

/// The parts of a text that a pattern leaves open, or None if they do not
/// match. A pattern has `{d}` for a decimal number, `{x}` for hex digits, `{w}`
/// for a word, and `{s}` for text without quotes, which may be empty.
pub fn matches<'a>(pattern: &str, mut text: &'a str) -> Option<Vec<&'a str>> {
    let mut parts = Vec::new();
    let mut pieces = pattern.split('{');
    text = text.strip_prefix(pieces.next()?)?;
    for piece in pieces {
        let (kind, literal) = piece.split_once('}')?;
        let fits = |c: char| match kind {
            "d" => c.is_ascii_digit(),
            "x" => c.is_ascii_hexdigit(),
            "w" => c.is_ascii_alphabetic(),
            _ => c != '"',
        };
        let end = text.find(|c| !fits(c)).unwrap_or(text.len());
        if end == 0 && kind != "s" {
            return None;
        }
        parts.push(&text[..end]);
        text = text[end..].strip_prefix(literal)?;
    }
    text.is_empty().then_some(parts)
}
