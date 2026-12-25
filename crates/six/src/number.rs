//! The values of options, read as Go's `strconv` does.

const SYNTAX: &str = "parse error";
const RANGE: &str = "value out of range";

pub fn boolean(text: &str) -> Result<bool, &'static str> {
    match text {
        "1" | "t" | "T" | "true" | "TRUE" | "True" => Ok(true),
        "0" | "f" | "F" | "false" | "FALSE" | "False" => Ok(false),
        _ => Err(SYNTAX),
    }
}

/// Reads a number that may have a sign, a prefix for its base, and underscores
/// between its digits.
pub fn integer(text: &str) -> Result<i64, &'static str> {
    let (negative, digits) = match text.as_bytes() {
        [b'-', rest @ ..] => (true, rest),
        [b'+', rest @ ..] => (false, rest),
        rest => (false, rest),
    };
    let (base, digits) = match digits {
        [b'0', b'x' | b'X', rest @ ..] => (16, rest),
        [b'0', b'o' | b'O', rest @ ..] => (8, rest),
        [b'0', b'b' | b'B', rest @ ..] => (2, rest),
        [b'0', rest @ ..] if !rest.is_empty() => (8, rest),
        rest => (10, rest),
    };
    let digits = match digits {
        [b'_', rest @ ..] if base != 10 => rest,
        rest => rest,
    };
    let mut value: i128 = 0;
    for group in digits.split(|&b| b == b'_') {
        if group.is_empty() {
            return Err(SYNTAX);
        }
        for &b in group {
            let digit = char::from(b).to_digit(base).ok_or(SYNTAX)?;
            value = value
                .saturating_mul(base.into())
                .saturating_add(digit.into());
        }
    }
    i64::try_from(if negative { -value } else { value }).map_err(|_| RANGE)
}
