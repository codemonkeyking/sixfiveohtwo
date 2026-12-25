//! Reads the part of Gherkin that the feature files use, and refuses the rest.
//! `make parity` compares it with the parser of Godog.

use std::iter::Enumerate;
use std::str::Lines;

/// A scenario with the steps of its background, or one row of an outline.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Scenario {
    /// Of the row, in an outline.
    pub line: usize,
    pub name: String,
    pub steps: Vec<Step>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step {
    pub line: usize,
    /// Without its keyword.
    pub text: String,
    pub doc: Option<String>,
}

const QUOTES: &str = "\"\"\"";

/// What the lines belong to.
enum Part {
    Start,
    Description,
    Background,
    Scenario,
    Outline,
    /// The names of the columns, once they are read.
    Examples(Option<Vec<String>>),
}

struct Reader<'a> {
    lines: Enumerate<Lines<'a>>,
    part: Part,
    background: Vec<Step>,
    /// The scenario or outline that is read.
    current: Scenario,
    /// Those that are complete.
    scenarios: Vec<Scenario>,
    /// How many there were before the current one.
    before: usize,
}

/// Reads a feature file. An error starts with the number of the line.
pub fn parse(source: &str) -> Result<Vec<Scenario>, String> {
    let mut reader = Reader {
        lines: source.lines().enumerate(),
        part: Part::Start,
        background: Vec::new(),
        current: Scenario {
            line: 0,
            name: String::new(),
            steps: Vec::new(),
        },
        scenarios: Vec::new(),
        before: 0,
    };
    while let Some((at, line)) = reader.lines.next() {
        reader
            .line(at + 1, line)
            .map_err(|(line, why)| format!("line {line}: {why}"))?;
    }
    reader
        .end()
        .map_err(|(line, why)| format!("line {line}: {why}"))?;
    Ok(reader.scenarios)
}

/// The number of a line, and what is wrong with it.
type Wrong = (usize, String);

impl Reader<'_> {
    fn line(&mut self, at: usize, full: &str) -> Result<(), Wrong> {
        let line = full.trim();
        let unknown = || Err((at, format!("not known here: {line}")));
        if line.is_empty() || line.starts_with('#') {
            return Ok(());
        }
        if let Some((keyword, name)) = line.split_once(':') {
            let next = match (keyword, &self.part) {
                ("Feature", Part::Start) => Some(Part::Description),
                ("Background", Part::Description) => Some(Part::Background),
                ("Examples", Part::Outline) => Some(Part::Examples(None)),
                ("Scenario" | "Scenario Outline", Part::Start) => return unknown(),
                ("Scenario", _) => Some(Part::Scenario),
                ("Scenario Outline", _) => Some(Part::Outline),
                ("Feature" | "Background" | "Examples" | "Rule", _) => return unknown(),
                _ => None,
            };
            if let Some(next) = next {
                if matches!(next, Part::Scenario | Part::Outline) {
                    self.end()?;
                    self.current = Scenario {
                        line: at,
                        name: name.trim().into(),
                        steps: Vec::new(),
                    };
                }
                self.part = next;
                return Ok(());
            }
        }
        match &mut self.part {
            Part::Description if !line.starts_with(['@', '|', '"']) => Ok(()),
            Part::Background => {
                let step = read_step(&mut self.lines, &mut self.background, at, full)?;
                step.map_or_else(unknown, Ok)
            }
            Part::Scenario | Part::Outline => {
                let step = read_step(&mut self.lines, &mut self.current.steps, at, full)?;
                step.map_or_else(unknown, Ok)
            }
            Part::Examples(names) => {
                let Some(row) = cells(line) else {
                    return unknown();
                };
                let Some(names) = names else {
                    *names = Some(row);
                    return Ok(());
                };
                if names.len() != row.len() {
                    return Err((at, format!("{} cells, not {}", row.len(), names.len())));
                }
                let fill = |text: &str| {
                    let columns = names.iter().zip(&row);
                    columns.fold(text.to_owned(), |text, (name, value)| {
                        text.replace(&format!("<{name}>"), value)
                    })
                };
                let steps = self.current.steps.iter().map(|step| Step {
                    line: step.line,
                    text: fill(&step.text),
                    doc: step.doc.as_deref().map(fill),
                });
                self.scenarios.push(Scenario {
                    line: at,
                    name: fill(&self.current.name),
                    steps: self.background.iter().cloned().chain(steps).collect(),
                });
                Ok(())
            }
            _ => unknown(),
        }
    }

    /// Completes the current scenario.
    fn end(&mut self) -> Result<(), Wrong> {
        let line = self.current.line;
        match self.part {
            Part::Scenario | Part::Outline | Part::Examples(_) if self.current.steps.is_empty() => {
                return Err((line, "a scenario without steps".into()));
            }
            Part::Scenario => {
                let mut scenario = self.current.clone();
                scenario.steps.splice(..0, self.background.iter().cloned());
                self.scenarios.push(scenario);
            }
            Part::Outline | Part::Examples(_) if self.scenarios.len() == self.before => {
                return Err((line, "an outline without examples".into()));
            }
            _ => {}
        }
        self.before = self.scenarios.len();
        Ok(())
    }
}

/// Reads a step, or the doc string of the last one. The result is None if the
/// line is neither.
fn read_step(
    lines: &mut Enumerate<Lines>,
    steps: &mut Vec<Step>,
    at: usize,
    full: &str,
) -> Result<Option<()>, Wrong> {
    let line = full.trim();
    if line == QUOTES {
        let Some(step) = steps.last_mut().filter(|step| step.doc.is_none()) else {
            return Ok(None);
        };
        let indent = full.len() - full.trim_start().len();
        step.doc = Some(doc_string(lines, indent).ok_or((at, "a doc string without end".into()))?);
        return Ok(Some(()));
    }
    let keywords = ["Given ", "When ", "Then ", "And ", "But ", "* "];
    let text = keywords.iter().find_map(|word| line.strip_prefix(word));
    Ok(text.map(|text| {
        steps.push(Step {
            line: at,
            text: text.trim().into(),
            doc: None,
        });
    }))
}

/// Reads to the closing quotes. The indent of the opening ones is left out.
fn doc_string(lines: &mut Enumerate<Lines>, indent: usize) -> Option<String> {
    let mut text = Vec::new();
    for (_, line) in lines {
        if line.trim() == QUOTES {
            return Some(text.join("\n"));
        }
        let spaces = line.len() - line.trim_start().len();
        text.push(line[spaces.min(indent)..].replace("\\\"\\\"\\\"", QUOTES));
    }
    None
}

/// The cells of a table's row, or None if it is not one.
fn cells(line: &str) -> Option<Vec<String>> {
    let mut row = Vec::new();
    let mut cell = String::new();
    let mut rest = line.strip_prefix('|')?.chars();
    while let Some(c) = rest.next() {
        match c {
            '|' => row.push(unescape(std::mem::take(&mut cell).trim())),
            // Kept for now, so that no blank it stands for is trimmed.
            '\\' => cell.extend([c].into_iter().chain(rest.next())),
            _ => cell.push(c),
        }
    }
    cell.trim().is_empty().then_some(row)
}

fn unescape(cell: &str) -> String {
    let mut text = String::new();
    let mut rest = cell.chars();
    while let Some(c) = rest.next() {
        match (c, rest.clone().next()) {
            ('\\', Some(next @ ('n' | '|' | '\\'))) => {
                rest.next();
                text.push(if next == 'n' { '\n' } else { next });
            }
            _ => text.push(c),
        }
    }
    text
}
