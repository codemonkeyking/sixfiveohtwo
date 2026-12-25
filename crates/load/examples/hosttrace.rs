//! The Rust side of `make parity` for the assembler and the screen (ADR
//! 0135). `internal/parity/hosttrace` does the same in Go; see `cputrace` for
//! the rules.
//!
//! ```text
//! hosttrace [-block name] -cases sources.txt file.asm ...
//! ```

use std::path::Path;
use std::process::ExitCode;
use std::{env, fs};

use go65_assemble::{Error, Options, Segment, assemble, assemble_file, assemble_overlays};
use go65_cpu::Cpu;
use go65_display::{Image, format_glyph_page, format_plain_page, format_text_page, snapshot};
use go65_text::*;
use go65_trace::{FNV_BASIS, Line, Random, digest};

const DAMAGED_LINES: usize = 40000; // to assemble for each file
const DAMAGED_COPIES: usize = 200; // at most
const SCREEN_BLOCKS: u32 = 12;
const SCREEN_CASES: u32 = 5;

fn memory(b: &Bank) -> String {
    format!("{:016X}", digest(FNV_BASIS, b))
}

/// An error text. One that quotes a damaged character may differ.
fn message(err: &Error) -> String {
    if err.0.contains('\u{fffd}') {
        return "invalid UTF-8".into();
    }
    err.to_string()
}

fn outcome(c: &Cpu, result: Result<(u16, Vec<Segment>), Error>) -> String {
    let mut text = match &result {
        Ok((origin, _)) => format!("origin {origin:04X}"),
        Err(err) => format!("error {}", message(err)),
    };
    for Segment { n, bytes } in result.iter().flat_map(|(_, segments)| segments) {
        let digest = digest(FNV_BASIS, bytes);
        text += &format!(" segment {n} of {}: {digest:016X}", bytes.len());
    }
    let state = c.core.format_state();
    format!("{text} {state} memory {}", memory(&c.core.memory))
}

fn file(path: &Path, line: Line) {
    let mut c = Cpu::new();
    let result = assemble_file(&mut c, path);
    line(&outcome(&c, result.map(|origin| (origin, Vec::new()))));
    match go65_assemble::hostfile::read(path) {
        Ok(body) => overlays(&body, path.parent().unwrap(), line),
        Err(err) => line(&err),
    }
}

fn overlays(source: &[u8], dir: &Path, line: Line) {
    let mut c = Cpu::new();
    let options = Options {
        dir: Some(dir),
        root: Some(dir),
        allow: None,
    };
    let result = assemble_overlays(&mut c, source, &options);
    line(&outcome(&c, result));
}

const DAMAGE: &[u8] = b" \t\r\x0b,;:\"'()#$<>+=*.AXYaxy019\xa0\xc2";

/// Makes one small change somewhere in `body`.
fn spoil(body: &[u8], r: &mut Random) -> Vec<u8> {
    let kind = r.below(6);
    let at = r.below(body.len() as u64) as usize;
    let (head, tail) = (&body[..at], &body[at + 1..]);
    let was = &body[at..=at];
    let start = head.iter().rposition(|&b| b == b'\n').map_or(0, |n| n + 1);
    let end = body[at..].iter().position(|&b| b == b'\n');
    let end = end.map_or(body.len(), |n| at + n);
    match kind {
        0 => [head, tail].concat(),
        1 => [head, was, was, tail].concat(),
        2 => match tail {
            [] => body.to_vec(),
            [next, tail @ ..] => [head, &[*next], was, tail].concat(),
        },
        3 => {
            let c = DAMAGE[r.below(DAMAGE.len() as u64) as usize];
            [head, &[c], tail].concat()
        }
        4 => [&body[..start], &body[end..]].concat(),
        _ => [&body[..end], b"\n", &body[start..end], &body[end..]].concat(),
    }
}

fn damaged(path: &Path, r: &mut Random, line: Line) {
    let body = fs::read(path).unwrap_or_default();
    if body.is_empty() {
        line("no source");
        return;
    }
    let lines = body.iter().filter(|&&b| b == b'\n').count();
    let copies = DAMAGED_COPIES.min(DAMAGED_LINES / (lines + 1) + 1);
    for _ in 0..copies {
        let mut source = body.clone();
        for _ in 0..=r.below(3) {
            source = spoil(&source, r);
            if source.is_empty() {
                source.clone_from(&body);
            }
        }
        overlays(&source, path.parent().unwrap(), line);
    }
}

fn text_cells(r: &mut Random, line: Line) {
    fn result<T: std::fmt::UpperHex>(v: Result<T, go65_text::Error>) -> String {
        v.map_or_else(|err| err.to_string(), |v| format!("{v:04X}"))
    }
    for row in -1..=24 {
        for col in -1..=80 {
            let glyph = result(glyph_address(row, col));
            line(&format!("{glyph} {}", result(color_address(row, col))));
        }
    }
    for fg in -1..=16 {
        for bg in -1..=16 {
            line(&result(pack_color(fg, bg)));
        }
    }
    let mut b: Box<Bank> = Box::new([0; 0x10000]);
    init_palette(&mut b);
    init_font(&mut b);
    line(&memory(&b));
    for slot in -1..=256 {
        let color = read_palette(&b, slot);
        let [r, g, bl, a] = color.unwrap_or_default();
        line(&format!("{r} {g} {bl} {a} {}", color.is_ok()));
    }
    for c in 0..=255 {
        let rows = glyph(c).map(|row| format!("{row:02X}"));
        line(&rows.concat());
    }
    for _ in 0..200 {
        let mut near = |n: u64| r.below(n) as i64 - 1;
        let (row, col, fg, bg) = (near(26), near(82), near(18), near(18));
        let text = vec![b'x'; r.below(200) as usize];
        let written = write_string(&mut b, row, col, &text, fg, bg);
        line(&format!("{} {}", result(written.map(|()| 0)), memory(&b)));
    }
}

fn screens(r: &mut Random, line: Line) {
    fn text(s: &str) -> String {
        format!("{} {:016X}", s.len(), digest(FNV_BASIS, s.as_bytes()))
    }
    fn picture(p: &Image) -> String {
        let digest = digest(FNV_BASIS, &p.rgba);
        format!("{}x{} {} {digest:016X}", p.width, p.height, p.rgba.len())
    }
    let mut fill = || -> Box<Bank> {
        let mut b: Box<Bank> = Box::new([0; 0x10000]);
        for chunk in b.as_chunks_mut().0 {
            *chunk = r.draw().to_le_bytes();
        }
        b
    };
    for i in 0..SCREEN_CASES {
        let (mut b, shown, other) = (fill(), fill(), fill());
        if i % 2 == 0 {
            // Mostly text, and mostly opaque.
            for glyph in &mut b[TEXT_BASE..TEXT_BASE + TEXT_CELLS] {
                *glyph &= 0x7f;
            }
            for slot in (0..PALETTE_SLOTS).filter(|slot| slot % 4 != 0) {
                b[PALETTE_BASE + slot * 4 + 3] = 255;
            }
        }
        let (shown, other) = (Some(&*shown), Some(&*other));
        line(&format!("glyphs {}", text(&format_glyph_page(&b))));
        line(&format!("plain {}", text(&format_plain_page(&b))));
        line(&format!("color {}", text(&format_text_page(&b))));
        for (name, mode, shown, other) in [
            ("text", 0, shown, other),
            ("blended", 1, shown, other),
            ("alone", 1, shown, None),
            ("none", 1, None, other),
        ] {
            let shot = snapshot(mode, &b, shown, other);
            line(&format!("{name} {}", picture(&shot)));
        }
    }
}

fn start() -> Result<(), String> {
    let (mut only, mut cases) = (None, None);
    let mut args = env::args().skip(1).peekable();
    while let Some(option) = args.next_if(|arg| arg.starts_with('-')) {
        let value = args.next().ok_or(format!("{option}: value missing"))?;
        match option.as_str() {
            "-block" => only = Some(value).filter(|name| !name.is_empty()),
            "-cases" => cases = Some(value),
            _ => return Err(format!("unknown option {option}")),
        }
    }
    let cases = cases.ok_or("-cases missing")?;
    let sources = fs::read_to_string(&cases).map_err(|err| format!("{cases}: {err}"))?;
    let traced = go65_trace::run(only, |t| {
        for (i, source) in sources.split("%%\n").enumerate() {
            t.block(&format!("source {i}"), |_, line| {
                overlays(source.as_bytes(), Path::new("."), line);
                let mut c = Cpu::new();
                let result = assemble(&mut c, source.as_bytes());
                line(&outcome(&c, result.map(|origin| (origin, Vec::new()))));
            })?;
        }
        for path in args {
            let at = Path::new(&path);
            t.block(&format!("file {path}"), |_, line| file(at, line))?;
            t.block(&format!("damaged {path}"), |r, line| damaged(at, r, line))?;
        }
        t.block("text", text_cells)?;
        for i in 0..SCREEN_BLOCKS {
            t.block(&format!("screen {i}"), screens)?;
        }
        Ok(())
    });
    traced.map_err(|err| err.to_string())
}

fn main() -> ExitCode {
    match start() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("hosttrace: {err}");
            ExitCode::FAILURE
        }
    }
}
