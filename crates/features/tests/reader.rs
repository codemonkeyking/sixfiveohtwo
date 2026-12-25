use go65_features::gherkin::{Scenario, Step, parse};
use go65_features::pattern::matches;

fn step(line: usize, text: &str, doc: Option<&str>) -> Step {
    Step {
        line,
        text: text.into(),
        doc: doc.map(str::to_owned),
    }
}

#[test]
fn a_background_comes_before_each_scenario() {
    let source = "# a comment
Feature: Things
  As a reader
  I want text

  Background:
    Given a thing

  Scenario: One: two
    # more
    When it runs
    Then it \"ran\"
  Scenario: Other
    * it stops
";
    let want = [
        Scenario {
            line: 9,
            name: "One: two".into(),
            steps: vec![
                step(7, "a thing", None),
                step(11, "it runs", None),
                step(12, "it \"ran\"", None),
            ],
        },
        Scenario {
            line: 13,
            name: "Other".into(),
            steps: vec![step(7, "a thing", None), step(14, "it stops", None)],
        },
    ];
    assert_eq!(parse(source).unwrap(), want);
}

#[test]
fn an_outline_is_written_out() {
    let source = r#"Feature: F
  Scenario Outline: Of <a>
    Given <a> and <b>, not <c>
      """
      <b>
      """

    Examples:
      | a      | b |
      | x\ny   | 1 |
      # none
      | p\|q\\n |   |
"#;
    let got = parse(source).unwrap();
    let texts: Vec<_> = got
        .iter()
        .map(|s| (s.line, &*s.name, &s.steps[0]))
        .collect();
    let first = step(3, "x\ny and 1, not <c>", Some("1"));
    let second = step(3, "p|q\\n and , not <c>", Some(""));
    assert_eq!(texts, [(10, "Of x\ny", &first), (12, "Of p|q\\n", &second)]);
}

#[test]
fn a_doc_string_keeps_its_text() {
    let source = "Feature: F
  Scenario: S
    Given a file:
      \"\"\"
      # no comment
        Given | in

    left
      a\\nb \\\"\\\"\\\"\x20
      \"\"\"
    Then done
";
    let doc = "# no comment\n  Given | in\n\nleft\na\\nb \"\"\" ";
    let want = [step(3, "a file:", Some(doc)), step(11, "done", None)];
    assert_eq!(parse(source).unwrap()[0].steps, want);
}

#[test]
fn what_it_does_not_know_is_refused() {
    let outline = "Feature: F\nScenario Outline: O\nGiven <a>\n";
    for (source, line) in [
        ("Scenario: S\n", 1),
        ("Feature: F\nFeature: G\n", 2),
        ("Feature: F\nScenario: S\nWhne it runs\n", 3),
        ("Feature: F\nScenario: S\nGiven a\nScenario: T\n", 4),
        ("Feature: F\nRule: R\n", 2),
        ("Feature: F\n@tag\nScenario: S\n", 2),
        ("Feature: F\nScenario: S\nGiven a\n| a |\n", 4),
        ("Feature: F\nScenario: S\nGiven a\nExamples:\n", 4),
        ("Feature: F\nScenario: S\nGiven a\nBackground:\n", 4),
        ("Feature: F\nScenario: S\n\"\"\"\n\"\"\"\n", 3),
        ("Feature: F\nScenario: S\nGiven a\n\"\"\"\nb\n", 4),
        ("Feature: F\nScenario: S\nGiven a\n\"\"\"json\n\"\"\"\n", 4),
        (outline, 2),
        (&format!("{outline}Examples:\n| a |\n"), 2),
        (&format!("{outline}Examples:\n| a |\n| 1 | 2 |\n"), 6),
        (&format!("{outline}Examples:\n| a |\n| 1\n"), 6),
    ] {
        let err = parse(source).expect_err(source);
        assert!(err.starts_with(&format!("line {line}: ")), "{source}{err}");
    }
}

#[test]
fn a_pattern_gives_the_parts_it_leaves_open() {
    let all = |pattern, text| matches(pattern, text);
    assert_eq!(
        all("bank {d} is ${x}", "bank 12 is $0aF"),
        Some(vec!["12", "0aF"])
    );
    assert_eq!(all("\"{s}\" is {w}", "\"\" is on"), Some(vec!["", "on"]));
    assert_eq!(all("a \"{s}\":", "a \"b\nc\":"), Some(vec!["b\nc"]));
    assert_eq!(all("none", "none"), Some(vec![]));
    for (pattern, text) in [
        ("bank {d}", "bank "),
        ("bank {d}", "bank 1x"),
        ("bank {d}", "a bank 1"),
        ("${x}", "$G0"),
        ("is {w}", "is 4"),
        ("\"{s}\"", "\"a\" \"b\""),
    ] {
        assert_eq!(all(pattern, text), None, "{pattern} takes {text}");
    }
}
