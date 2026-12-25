//! Small matchers over bytes, in place of the patterns of the Go assembler
//! (ADR 0135). "Space" is what `\s` matches there; `trim` takes more, as Go's
//! `strings.TrimSpace` does.

/// White space beyond ASCII, in UTF-8.
const WIDE_SPACES: [&[u8]; 19] = [
    b"\xc2\x85",
    b"\xc2\xa0",
    b"\xe1\x9a\x80",
    b"\xe2\x80\x80",
    b"\xe2\x80\x81",
    b"\xe2\x80\x82",
    b"\xe2\x80\x83",
    b"\xe2\x80\x84",
    b"\xe2\x80\x85",
    b"\xe2\x80\x86",
    b"\xe2\x80\x87",
    b"\xe2\x80\x88",
    b"\xe2\x80\x89",
    b"\xe2\x80\x8a",
    b"\xe2\x80\xa8",
    b"\xe2\x80\xa9",
    b"\xe2\x80\xaf",
    b"\xe2\x81\x9f",
    b"\xe3\x80\x80",
];

pub fn trim(mut text: &[u8]) -> &[u8] {
    let narrow = |b: &u8| b.is_ascii_whitespace() || *b == 0x0b;
    loop {
        let before = text.len();
        while let Some((_, rest)) = text.split_first().filter(|(b, _)| narrow(b)) {
            text = rest;
        }
        while let Some((_, rest)) = text.split_last().filter(|(b, _)| narrow(b)) {
            text = rest;
        }
        for space in WIDE_SPACES {
            text = text.strip_prefix(space).unwrap_or(text);
            text = text.strip_suffix(space).unwrap_or(text);
        }
        if text.len() == before {
            return text;
        }
    }
}

pub fn is_word(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

/// Splits a word of at least one letter, digit or underscore from what
/// follows it: `^(\w+)(.*)$`.
pub fn word(text: &[u8]) -> Option<(&[u8], &[u8])> {
    let n = text.iter().take_while(|&&b| is_word(b)).count();
    (n > 0).then(|| text.split_at(n))
}

/// Drops spaces: `^\s*(.*)$`.
pub fn skip(text: &[u8]) -> &[u8] {
    text.trim_ascii_start()
}

/// Drops spaces, but leaves the last one if there is nothing else:
/// `^\s*(.+)$`.
pub fn some(text: &[u8]) -> Option<&[u8]> {
    match skip(text) {
        [] => text.last_chunk::<1>().map(|last| &last[..]),
        rest => Some(rest),
    }
}

/// Drops at least one space before at least one byte: `^\s+(.+)$`.
pub fn spaced(text: &[u8]) -> Option<&[u8]> {
    let (first, rest) = text.split_first()?;
    first.is_ascii_whitespace().then(|| some(rest)).flatten()
}

/// Nothing, or at least one space before anything: `^(?:\s+(.*))?$`.
pub fn argument(text: &[u8]) -> Option<&[u8]> {
    match text.first() {
        None => Some(text),
        Some(b) => b.is_ascii_whitespace().then(|| skip(text)),
    }
}

/// Drops a prefix in either case.
pub fn prefix<'a>(text: &'a [u8], prefix: &str) -> Option<&'a [u8]> {
    let (head, rest) = text.split_at_checked(prefix.len())?;
    head.eq_ignore_ascii_case(prefix.as_bytes()).then_some(rest)
}

/// Drops a suffix in either case.
pub fn suffix<'a>(text: &'a [u8], suffix: &str) -> Option<&'a [u8]> {
    let at = text.len().checked_sub(suffix.len())?;
    let (rest, tail) = text.split_at(at);
    tail.eq_ignore_ascii_case(suffix.as_bytes()).then_some(rest)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trim_takes_wide_spaces() {
        let text = "\u{b}\u{a0} \u{2003}a b\u{3000}\u{85}\r\n";
        assert_eq!(trim(text.as_bytes()), b"a b");
        assert_eq!(trim("\u{2028}".as_bytes()), b"");
        assert_eq!(trim("\u{200b}".as_bytes()), "\u{200b}".as_bytes());
    }

    #[test]
    fn spaces_before_something() {
        assert_eq!(spaced(b"  a "), Some(&b"a "[..]));
        assert_eq!(spaced(b"a"), None);
        assert_eq!(spaced(b" "), None);
        assert_eq!(spaced(b"  "), Some(&b" "[..]));
        assert_eq!(some(b""), None);
        assert_eq!(some(b" "), Some(&b" "[..]));
        assert_eq!(argument(b""), Some(&b""[..]));
        assert_eq!(argument(b" "), Some(&b""[..]));
        assert_eq!(argument(b"x"), None);
    }

    #[test]
    fn either_case() {
        assert_eq!(prefix(b".BYTE 1", ".byte"), Some(&b" 1"[..]));
        assert_eq!(prefix(b".by", ".byte"), None);
        assert_eq!(suffix(b"($1),y", "),Y"), Some(&b"($1"[..]));
        assert_eq!(suffix(b"y", "),Y"), None);
    }
}
