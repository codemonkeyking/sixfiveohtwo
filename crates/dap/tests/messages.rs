//! JSON and the frames around it (ADR 0192).

use six_dap::json::{Json, object};
use six_dap::wire::{LONGEST, Messages, frame};

#[test]
fn json_is_read_and_written() {
    for (text, want) in [
        (" null ", "null"),
        ("[true,false , []]", "[true,false,[]]"),
        (
            "{\"a\":{},\"b\":[1,-2.5,1e3,0]}",
            "{\"a\":{},\"b\":[1,-2.5,1000,0]}",
        ),
        (
            r#""\"\\\/\n\t\u0041\u00e9\ud83d\ude00""#,
            "\"\\\"\\\\/\\u000a\\u0009Aé😀\"",
        ),
        (
            r#""\ud83dx\ude00\ud83d\u0041""#,
            "\"\u{fffd}x\u{fffd}\u{fffd}A\"",
        ),
        ("\"é\"", "\"é\""),
    ] {
        let read = Json::parse(text.as_bytes()).unwrap();
        assert_eq!(read.to_string(), want, "{text}");
        assert_eq!(Json::parse(want.as_bytes()).unwrap(), read);
    }
}

#[test]
fn bad_json_is_refused() {
    for text in [
        "",
        "{",
        "[1,]",
        "[1 2]",
        "{\"a\"}",
        "{\"a\":}",
        "{a:1}",
        "\"",
        "\"\\x\"",
        "\"\\u12\"",
        "\"\\u12é4\"",
        "\"\n\"",
        "tru",
        "nul",
        "01",
        ".5",
        "5.",
        "-",
        "+1",
        "1e999",
        "1 1",
        "\"\\",
    ] {
        let read = Json::parse(text.as_bytes());
        assert!(read.is_err(), "{text:?}: {read:?}");
    }
    assert!(Json::parse(b"\"\xff\"").is_err());
    let deep = "[".repeat(100_000);
    assert!(Json::parse(deep.as_bytes()).unwrap_err().contains("deeper"));
}

#[test]
fn members_and_kinds() {
    let json = object([
        ("n", 5.into()),
        ("t", "x".into()),
        ("l", vec![true.into()].into()),
    ]);
    assert_eq!(json.get("n").number(), Some(5));
    assert_eq!(json.get("t").text(), Some("x"));
    assert!(json.get("l").list()[0].is_true());
    assert_eq!(json.get("none"), &Json::Null);
    assert_eq!(Json::Null.get("a").text(), None);
    assert_eq!(
        (Json::Number(-1.0).number(), Json::Number(-1.0).integer()),
        (None, Some(-1))
    );
    assert_eq!(Json::Number(1.5).number(), None);
    assert_eq!(Json::Null.list(), []);
}

#[test]
fn messages_may_come_in_pieces_or_together() {
    let (one, two) = (object([("a", 1.into())]), Json::from("é"));
    let all = [frame(&one), frame(&two)].concat();
    assert!(all.starts_with(b"Content-Length: 7\r\n\r\n{\"a\":1}"));
    let mut messages = Messages::default();
    messages.push(&all);
    assert_eq!(messages.take(), Ok(Some(one.clone())));
    assert_eq!(messages.take(), Ok(Some(two.clone())));
    assert_eq!(messages.take(), Ok(None));
    let mut found = Vec::new();
    for b in all {
        messages.push(&[b]);
        found.extend(messages.take().unwrap());
    }
    assert_eq!(found, [one, two]);
}

#[test]
fn others_are_not_answered() {
    let refused = |bytes: &[u8]| {
        let mut messages = Messages::default();
        messages.push(bytes);
        messages.take().is_err()
    };
    assert!(refused(b"POST / HTTP/1.1\r\n"));
    assert!(refused(b"G"));
    assert!(refused(b"Content-Length: x\r\n\r\n"));
    assert!(refused(b"Content-Length: -5\r\n\r\n"));
    assert!(refused(b"Content-Length: 3\r\n\r\n{a}"));
    assert!(refused(&[b"Content-Length: ", &[b'1'; 300][..]].concat()));
    let length = |n: usize| format!("Content-Length: {n}\r\n\r\n").into_bytes();
    assert!(refused(&length(LONGEST + 1)));
    assert!(!refused(&length(LONGEST)));
    assert!(!refused(b"Content-Le"));
}
