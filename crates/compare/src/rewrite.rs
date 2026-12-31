//! Puts instructions of the 65C02 into the library of mcc, which is written for
//! the 6502. The program itself has them from `mcc -65c02` (ADR 0206).
//!
//! Only straight lines of code change. What a register or flag holds counts as
//! needed at a label, a jump, a call and a branch, so it has to be written
//! again before.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::Path;

use six_assemble::{Options, listing};
use six_examples::repository;

use crate::image::Image;

/// A line: a label, or an instruction, or anything else, which is left alone.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Line {
    Code(String, String),
    /// Something that ends a straight line, or a line of the program itself.
    Other(String),
}

impl Line {
    fn text(&self) -> String {
        match self {
            Line::Code(name, operand) => format!("  {name} {operand}"),
            Line::Other(text) => text.clone(),
        }
    }

    fn is(&self, want: &str, with: &str) -> bool {
        matches!(self, Line::Code(name, operand) if name == want && operand == with)
    }
}

fn code(name: &str, operand: &str) -> Line {
    Line::Code(name.into(), operand.into())
}

/// Reads a source with its includes, whose paths begin at examples/. Only what may
/// change is `Code`: all of the includes, and the source itself if it is `open`.
fn lines(source: &str, open: bool) -> Result<Vec<Line>, String> {
    let mut all = Vec::new();
    for line in source.lines() {
        let line = line.split(';').next().unwrap_or_default().trim_end();
        if let Some(name) = line.strip_prefix(".include \"/") {
            let path = repository()
                .join("examples")
                .join(name.trim_end_matches('"'));
            let text = fs::read_to_string(&path);
            let text = text.map_err(|err| format!("{}: {err}", path.display()))?;
            all.extend(lines(&text, true)?);
            continue;
        }
        let (name, rest) = line.trim().split_at_checked(3).unwrap_or_default();
        let instruction = name.bytes().all(|b| b.is_ascii_uppercase())
            && (rest.is_empty() || rest.starts_with(' '))
            && !rest.trim_start().starts_with('=');
        if open && instruction && !name.is_empty() {
            all.push(code(name, rest.trim()));
        } else if !line.trim().is_empty() {
            all.push(Line::Other(line.into()));
        }
    }
    Ok(all)
}

/// What an instruction may need or change.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Part {
    A,
    Y,
    /// N and Z.
    Flags,
}

/// Whether an instruction reads a part, and whether it writes all of it.
/// `None` when the straight line ends there.
fn effect(line: &Line, part: Part) -> Option<(bool, bool)> {
    let Line::Code(name, operand) = line else {
        return None;
    };
    let name = name.as_str();
    let accumulator = operand == "A";
    let (reads, writes) = match part {
        Part::A => {
            let shifts = ["ASL", "LSR", "ROL", "ROR", "INC", "DEC"].contains(&name);
            let reads = [
                "ADC", "SBC", "AND", "ORA", "EOR", "CMP", "BIT", "STA", "PHA", "TAX", "TAY",
            ];
            (
                reads.contains(&name) || shifts && accumulator,
                ["LDA", "PLA", "TXA", "TYA"].contains(&name),
            )
        }
        Part::Y => (
            operand.contains(",Y") || ["STY", "CPY", "TYA", "INY", "DEY", "PHY"].contains(&name),
            ["LDY", "TAY", "PLY"].contains(&name),
        ),
        Part::Flags => (
            name == "PHP",
            ![
                "STA", "STX", "STY", "STZ", "PHA", "PHX", "PHY", "TXS", "CLC", "SEC", "CLV", "CLD",
                "SED", "CLI", "SEI", "NOP", "BIT",
            ]
            .contains(&name),
        ),
    };
    let ends = name.starts_with('J')
        || name.starts_with('B') && name != "BIT"
        || ["RTS", "RTI"].contains(&name);
    (!ends).then_some((reads, writes))
}

/// Whether a part is written again before anything can need it.
fn unused(rest: &[Line], part: Part) -> bool {
    for line in rest {
        match effect(line, part) {
            None | Some((true, _)) => return false,
            Some((_, true)) => return true,
            Some(_) => {}
        }
    }
    false
}

/// Whether `STZ` has the mode of this operand of `STA`.
fn clears(operand: &str) -> bool {
    !operand.starts_with('(') && !operand.contains(",Y")
}

fn is_zero(operand: &str) -> bool {
    ["#$00", "#0", "#$0"].contains(&operand)
}

/// `LDA #0` and stores of it.
fn clear(lines: &[Line]) -> Option<(usize, Vec<Line>)> {
    let stores: Vec<_> = lines[1..]
        .iter()
        .map_while(|line| match line {
            Line::Code(name, operand) if name == "STA" && clears(operand) => {
                Some(code("STZ", operand))
            }
            _ => None,
        })
        .collect();
    let rest = &lines[1 + stores.len()..];
    let free = !stores.is_empty() && unused(rest, Part::A) && unused(rest, Part::Flags);
    free.then_some((1 + stores.len(), stores))
}

/// `LDY #0` before operands with `(zp),Y`, up to the end of what needs that 0.
fn point(lines: &[Line]) -> Option<(usize, Vec<Line>)> {
    const POINTS: [&str; 8] = ["ADC", "AND", "CMP", "EOR", "LDA", "ORA", "SBC", "STA"];
    let mut new = Vec::new();
    let mut changed = false;
    let mut flags_free = false;
    for (n, line) in lines.iter().enumerate().skip(1) {
        let Line::Code(name, operand) = line else {
            return None;
        };
        if name == "INY" && changed && flags_free {
            // Y was 0, and now it did not have to be.
            new.push(code("LDY", "#$01"));
            return Some((n + 1, new));
        }
        let (reads, writes) = effect(line, Part::Y)?;
        if writes {
            return (changed && flags_free).then_some((n, new));
        }
        let pointer = operand.strip_suffix(",Y").filter(|op| op.ends_with(')'));
        match pointer {
            Some(pointer) if POINTS.contains(&name.as_str()) => {
                changed = true;
                new.push(code(name, pointer));
            }
            _ if reads => return None,
            _ => new.push(line.clone()),
        }
        let (needed, set) = effect(line, Part::Flags)?;
        if needed && !flags_free {
            return None;
        }
        flags_free |= set;
    }
    None
}

/// `TXA` and `PHA`, or `PLA` and `TAX`, and the same with Y.
fn stack(lines: &[Line]) -> Option<(usize, Vec<Line>)> {
    let rest = lines.get(2..)?;
    for (first, second, one, flags) in [
        ("TXA", "PHA", "PHX", true),
        ("TYA", "PHA", "PHY", true),
        ("PLA", "TAX", "PLX", false),
        ("PLA", "TAY", "PLY", false),
    ] {
        if lines[0].is(first, "")
            && lines[1].is(second, "")
            && unused(rest, Part::A)
            && (!flags || unused(rest, Part::Flags))
        {
            return Some((2, vec![code(one, "")]));
        }
    }
    None
}

/// Changes all but the jumps.
fn shorten(lines: &[Line]) -> Vec<Line> {
    let mut new = Vec::new();
    let mut at = 0;
    // A `.byte` can hide the instruction behind it.
    let mut hidden = false;
    while at < lines.len() {
        let line = &lines[at];
        let rest = &lines[at..];
        let change = match line {
            Line::Code(name, operand) if name == "LDA" && is_zero(operand) => clear(rest),
            Line::Code(name, operand) if name == "LDY" && is_zero(operand) => point(rest),
            _ => stack(rest),
        };
        match change.filter(|_| !hidden) {
            Some((taken, by)) => {
                new.extend(by);
                at += taken;
            }
            None => {
                if let Line::Other(text) = line {
                    hidden = text.contains(".byte");
                }
                new.push(line.clone());
                at += 1;
            }
        }
    }
    new
}

/// Changes a source until nothing is left to change.
fn shortest(source: &str, open: bool) -> Result<Vec<Line>, String> {
    let mut old = lines(source, open)?;
    loop {
        let new = shorten(&old);
        if new == old {
            return Ok(new);
        }
        old = new;
    }
}

/// The label that marks a jump, and the one behind it.
fn mark(n: usize, behind: bool) -> String {
    format!("ZZ{n}{}", if behind { "B" } else { "A" })
}

/// The source with marks around each jump to a label, and `BRA` for those in
/// `short`. It also gives the targets of the jumps.
fn with_branches(lines: &[Line], short: &HashSet<usize>) -> (String, Vec<String>) {
    let mut text = String::new();
    let mut targets = Vec::new();
    for line in lines {
        match line {
            Line::Code(name, target) if name == "JMP" && !target.starts_with('(') => {
                let n = targets.len();
                let name = if short.contains(&n) { "BRA" } else { "JMP" };
                let (at, behind) = (mark(n, false), mark(n, true));
                text += &format!("{at}:\n  {name} {target}\n{behind}:\n");
                targets.push(target.clone());
            }
            _ => text += &(line.text() + "\n"),
        }
    }
    (text, targets)
}

fn labels(source: &str) -> Result<HashMap<String, u16>, String> {
    let options = Options {
        cmos: true,
        ..Options::default()
    };
    let found = listing(source.as_bytes(), Path::new(""), &options);
    Ok(found.map_err(|err| err.to_string())?.labels)
}

/// Rewrites the library of a source, and the source itself if it is `open`. A jump becomes a branch when that reaches its target and
/// is as fast, so within a page. Each branch makes the code shorter, so those
/// that reach before still do later, but the pages move.
pub fn rewrite(source: &str, open: bool) -> Result<String, String> {
    let lines = shortest(source, open)?;
    let (text, targets) = with_branches(&lines, &HashSet::new());
    let mut short: HashSet<usize> = (0..targets.len()).collect();
    let mut at = labels(&text)?;
    let mut reaches = true;
    loop {
        let good = |n: &usize| {
            let behind = at.get(&mark(*n, true));
            let target = at.get(&targets[*n]);
            behind.zip(target).is_some_and(|(&behind, &target)| {
                let far = i32::from(target) - i32::from(behind);
                (-120..=120).contains(&far) && (reaches || behind >> 8 == target >> 8)
            })
        };
        let kept: HashSet<usize> = short.iter().copied().filter(good).collect();
        let done = kept.len() == short.len() && !reaches;
        short = kept;
        let (text, _) = with_branches(&lines, &short);
        if done {
            return Ok(text);
        }
        reaches = false;
        at = labels(&text)?;
    }
}

/// The image of what mcc wrote for the 65C02.
pub fn image(assembly: &str) -> Result<Image, String> {
    Image::new(&rewrite(assembly, false)?, "F_run", "MCEND", true)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Checks what becomes of lines, which are given with `/` between them.
    #[track_caller]
    fn becomes(old: &str, new: &str) {
        let got = shortest(&old.replace('/', "\n"), true).unwrap();
        let got: Vec<_> = got.iter().map(|line| line.text()).collect();
        let got: Vec<_> = got.iter().map(|line| line.trim()).collect();
        assert_eq!(got.join("/"), new, "{old}");
    }

    #[test]
    fn stores_of_zero() {
        becomes("LDA #$00/STA $10/LDA $11", "STZ $10/LDA $11");
        becomes(
            "LDA #0/STA $10,X/STA v+1/STX $3/PLA",
            "STZ $10,X/STZ v+1/STX $3/PLA",
        );
        for same in [
            "LDA #$01/STA $10/LDA $11",
            "LDA #$00/STA $10/PHA/LDA $11",     // A is needed
            "LDA #$00/STA $10/LDX $11/STX $12", // or may be, behind this
            "LDA #$00/STA $10/JSR f/LDA $11",
            "LDA #$00/STA $10/L:/LDA $11",
            "LDA #$00/STA $10/RTS",
            "LDA #$00/STA $10/BEQ L/LDA $11", // Z is needed
            "LDA #$00/STA $10/PHP/LDA $11",
            "LDA #$00/STA (p),Y/LDA $11", // no such modes
            "LDA #$00/STA v,Y/LDA $11",
            ".byte $2C/LDA #$00/STA $10/LDA $11", // hidden in a BIT
        ] {
            becomes(same, same);
        }
    }

    #[test]
    fn pointers_without_an_index() {
        becomes("LDY #$00/LDA (p),Y/LDY #$02", "LDA (p)/LDY #$02");
        becomes(
            "LDY #$00/LDA (p),Y/STA q/INY/LDA (p),Y",
            "LDA (p)/STA q/LDY #$01/LDA (p),Y",
        );
        becomes(
            "LDY #0/CLC/LDA (p),Y/ADC (q),Y/TAY",
            "CLC/LDA (p)/ADC (q)/TAY",
        );
        for same in [
            "LDY #$01/LDA (p),Y/LDY #$02",
            "LDY #$00/LDA (p),Y/STY q/LDY #$02", // Y is needed
            "LDY #$00/LDA (p),Y/RTS",            // or may be, behind this
            "LDY #$00/LDA (p),Y/L:/LDY #$02",
            "LDY #$00/LDA v,Y/LDY #$02",       // no such mode
            "LDY #$00/STA (p),Y/PHP/LDY #$02", // the flags are needed
        ] {
            becomes(same, same);
        }
    }

    #[test]
    fn registers_on_the_stack() {
        becomes("TXA/PHA/LDA $10", "PHX/LDA $10");
        becomes("TYA/PHA/LDA $10", "PHY/LDA $10");
        becomes("PLA/TAX/LDA $10", "PLX/LDA $10");
        becomes("PLA/TAY/LDA $10", "PLY/LDA $10");
        for same in [
            "TXA/PHA/STA $10",
            "PLA/TAX/RTS",
            "TXA/PHA",
            "PHA/TXA/LDA $10",
        ] {
            becomes(same, same);
        }
    }

    /// The program itself is what mcc wrote.
    #[test]
    fn only_the_library_changes() {
        let source = "  LDA #$00\n  STA $10\n  LDA $11\n  JMP E\nE:\n";
        assert_eq!(super::rewrite(source, false).unwrap(), source);
        let library = "  JMP E\n.include \"/lib/mcc/crt.asm\"\nE:\n";
        let new = shortest(library, false).unwrap();
        assert!(new.iter().any(|line| line.text().starts_with("  STZ ")));
        assert_eq!(new[0].text(), "  JMP E");
    }

    fn rewrite(source: &str) -> Result<String, String> {
        super::rewrite(source, true)
    }

    #[test]
    fn jumps_within_a_page() {
        let filler = |n: usize| "  NOP\n".repeat(n);
        let source = |between: usize| {
            let between = filler(between);
            format!("* = $0A00\n  JMP near\n{between}near:\n  JMP (near)\n")
        };
        assert!(rewrite(&source(100)).unwrap().contains("BRA near"));
        assert!(rewrite(&source(130)).unwrap().contains("JMP near"));
        let across = format!("* = $0AF0\n  JMP near\n{}near:\n", filler(20));
        assert!(rewrite(&across).unwrap().contains("JMP near"));
        assert!(rewrite("  JMP $E000\n").unwrap().contains("JMP $E000"));
        assert!(rewrite("  LDA nothing\n").unwrap_err().contains("nothing"));
        assert!(rewrite(".include \"/nothing\"\n").is_err());
    }
}
