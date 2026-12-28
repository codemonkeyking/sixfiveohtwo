//! What an editor asks for, and what it is told: the requests and events of the
//! Debug Adapter Protocol.

use std::path::{Path, PathBuf};

use six_cpu::Core;
use six_debug::{Debug, Event, Go, Machine, Reason, Value};

use crate::json::{Json, object};

/// The machine has one thread.
const THREAD: usize = 1;
/// Longer arrays are read in parts.
const PART: usize = 100;
/// How many elements are given at once at most.
const MOST: usize = 4096;
/// How long the text of a value may be.
const LONG: usize = 200;

/// What a number stands for that the editor opens.
#[derive(Clone)]
enum Open {
    Locals(usize),
    Globals,
    Registers,
    Value(Value),
}

/// One conversation.
#[derive(Default)]
pub struct Talk {
    said: Vec<Json>,
    seq: usize,
    arguments: String,
    entry: bool,
    /// It has launched a program that has not ended.
    launched: bool,
    over: bool,
    /// What can be opened at this stop. The first has the number 1.
    open: Vec<Open>,
}

const NOT_STOPPED: &str = "the program is not stopped";
const NOT_OPEN: &str = "no program has been launched";

/// The arguments as the shell reads them.
fn arguments(args: &Json) -> String {
    match args {
        Json::Text(text) => text.clone(),
        args => {
            let quoted = args.list().iter().filter_map(Json::text).map(|arg| {
                if arg.is_empty() || arg.contains([' ', '*', '?', '|', '<', '>', ';']) {
                    format!("\"{arg}\"")
                } else {
                    arg.to_owned()
                }
            });
            quoted.collect::<Vec<_>>().join(" ")
        }
    }
}

fn hex(at: u16) -> Json {
    format!("0x{at:04X}").into()
}

fn base64(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for three in bytes.chunks(3) {
        let at = |n: usize| u32::from(three.get(n).copied().unwrap_or(0));
        let all = at(0) << 16 | at(1) << 8 | at(2);
        for n in 0..4 {
            if n > three.len() {
                out.push('=');
            } else {
                let digit = DIGITS[(all >> (18 - 6 * n) & 63) as usize];
                out.push(digit.into());
            }
        }
    }
    out
}

/// The path without links, so that two for one file are the same.
fn plain(path: &Path) -> PathBuf {
    path.canonicalize().unwrap_or_else(|_| path.to_owned())
}

fn registers(core: &Core) -> Vec<Json> {
    let flags = [
        (core.n, 'N'),
        (core.v, 'V'),
        (core.d, 'D'),
        (core.i, 'I'),
        (core.z, 'Z'),
        (core.c, 'C'),
    ];
    let flags: String = flags
        .iter()
        .map(|&(on, name)| if on { name } else { '-' })
        .collect();
    let byte = |b: u8| format!("${b:02X}");
    let all = [
        ("A", byte(core.a)),
        ("X", byte(core.x)),
        ("Y", byte(core.y)),
        ("S", byte(core.s)),
        ("PC", format!("${:04X}", core.pc)),
        ("Flags", flags),
        ("Cycles", core.cycles.to_string()),
    ];
    let one = |(name, value): (&str, String)| {
        object([
            ("name", name.into()),
            ("value", value.into()),
            ("variablesReference", 0.into()),
        ])
    };
    all.map(one).into()
}

impl Talk {
    /// Does what a message asks for, and answers.
    pub fn take(&mut self, message: &Json, machine: &mut dyn Machine) {
        if message.get("type").text() != Some("request") {
            return;
        }
        let command = message.get("command").text().unwrap_or_default();
        let result = self.answer(command, message.get("arguments"), machine);
        let done = result.is_ok();
        let mut answer = vec![
            ("type".to_owned(), "response".into()),
            ("request_seq".to_owned(), message.get("seq").clone()),
            ("command".to_owned(), command.into()),
            ("success".to_owned(), done.into()),
        ];
        match result {
            Ok(Json::Null) => {}
            Ok(body) => answer.push(("body".to_owned(), body)),
            Err(text) => answer.push(("message".to_owned(), text.into())),
        }
        // What the request led to is told after its answer.
        self.say(Json::Object(answer));
        match command {
            // The lines are known now, so the breakpoints may come.
            "launch" if done => self.event("initialized", Json::Null),
            "configurationDone" if done => {
                if let Err(text) = machine.start(&self.arguments, self.entry) {
                    self.launched = false;
                    machine.end();
                    let text = object([
                        ("category", "important".into()),
                        ("output", format!("{text}\n").into()),
                    ]);
                    self.event("output", text);
                    self.event("terminated", Json::Null);
                }
            }
            "terminate" if done => self.event("terminated", Json::Null),
            "disconnect" => self.over = true,
            _ => {}
        }
    }

    /// What is to be sent.
    pub fn said(&mut self) -> Vec<Json> {
        std::mem::take(&mut self.said)
    }

    /// The editor has said goodbye.
    pub fn is_over(&self) -> bool {
        self.over
    }

    /// Ends the program that this editor launched.
    pub fn leave(&mut self, machine: &mut dyn Machine) {
        if std::mem::take(&mut self.launched) {
            machine.end();
        }
        self.open.clear();
        self.over = false;
    }

    pub fn tell(&mut self, event: Event) {
        self.open.clear();
        let (reason, text) = match event {
            Event::Stopped(Reason::Stop(_)) => ("breakpoint", None),
            Event::Stopped(Reason::Step) => ("step", None),
            Event::Stopped(Reason::Entry) => ("entry", None),
            Event::Paused => ("pause", None),
            Event::Crashed(text) => ("exception", Some(text)),
            Event::Ended(status) => {
                self.launched = false;
                self.event("exited", object([("exitCode", usize::from(status).into())]));
                self.event("terminated", Json::Null);
                return;
            }
        };
        let mut body = vec![
            ("reason".to_owned(), reason.into()),
            ("threadId".to_owned(), THREAD.into()),
            ("allThreadsStopped".to_owned(), true.into()),
        ];
        if let Some(text) = text {
            body.push(("text".to_owned(), text.into()));
        }
        self.event("stopped", Json::Object(body));
    }

    fn say(&mut self, message: Json) {
        self.seq += 1;
        let Json::Object(mut members) = message else {
            return;
        };
        members.insert(0, ("seq".to_owned(), self.seq.into()));
        self.said.push(Json::Object(members));
    }

    fn event(&mut self, name: &str, body: Json) {
        let mut members = vec![
            ("type".to_owned(), "event".into()),
            ("event".to_owned(), name.into()),
        ];
        if body != Json::Null {
            members.push(("body".to_owned(), body));
        }
        self.say(Json::Object(members));
    }

    fn answer(
        &mut self,
        command: &str,
        args: &Json,
        machine: &mut dyn Machine,
    ) -> Result<Json, String> {
        match command {
            "initialize" => Ok(object([
                ("supportsConfigurationDoneRequest", true.into()),
                ("supportsEvaluateForHovers", true.into()),
                ("supportsReadMemoryRequest", true.into()),
                ("supportsTerminateRequest", true.into()),
            ])),
            "launch" => {
                let program = args.get("program").text().ok_or("launch has no program")?;
                if self.launched {
                    return Err("a program has been launched already".into());
                }
                machine.open(Path::new(program))?;
                self.launched = true;
                self.arguments = arguments(args.get("args"));
                self.entry = args.get("stopOnEntry").is_true();
                Ok(Json::Null)
            }
            "configurationDone" => machine.debug().map(|_| Json::Null).ok_or(NOT_OPEN.into()),
            "setBreakpoints" => Ok(set_breakpoints(args, machine)),
            "threads" => {
                let thread = object([("id", THREAD.into()), ("name", "6502".into())]);
                Ok(object([("threads", vec![thread].into())]))
            }
            "stackTrace" => stack(args, machine),
            "scopes" => self.scopes(args, machine),
            "variables" => self.variables(args, machine),
            "evaluate" => self.evaluate(args, machine),
            "readMemory" => read_memory(args, machine.core()),
            "continue" => {
                self.go(Go::On, machine)?;
                Ok(object([("allThreadsContinued", true.into())]))
            }
            "next" => self.go(Go::Next, machine),
            "stepIn" => self.go(Go::Step, machine),
            "stepOut" => self.go(Go::Out, machine),
            "pause" => {
                machine.debug().ok_or(NOT_OPEN)?;
                machine.pause();
                Ok(Json::Null)
            }
            "terminate" | "disconnect" => {
                self.leave(machine);
                Ok(Json::Null)
            }
            other => Err(format!("no request {other}")),
        }
    }

    fn go(&mut self, how: Go, machine: &mut dyn Machine) -> Result<Json, String> {
        machine.stopped().ok_or(NOT_STOPPED)?;
        self.open.clear();
        machine.go(how);
        Ok(Json::Null)
    }

    /// Gives a number to what can be opened.
    fn number(&mut self, open: Open) -> Json {
        self.open.push(open);
        self.open.len().into()
    }

    fn scopes(&mut self, args: &Json, machine: &dyn Machine) -> Result<Json, String> {
        machine.stopped().ok_or(NOT_STOPPED)?;
        let call = args.get("frameId").number().unwrap_or(1).saturating_sub(1);
        let all = [
            ("Locals", Open::Locals(call), false),
            ("Globals", Open::Globals, true),
            ("Registers", Open::Registers, true),
        ];
        let scopes: Vec<Json> = all
            .map(|(name, open, expensive)| {
                object([
                    ("name", name.into()),
                    ("variablesReference", self.number(open)),
                    ("expensive", expensive.into()),
                ])
            })
            .into();
        Ok(object([("scopes", scopes.into())]))
    }

    fn variables(&mut self, args: &Json, machine: &dyn Machine) -> Result<Json, String> {
        let (debug, core) = machine.stopped().ok_or(NOT_STOPPED)?;
        let number = args.get("variablesReference").number().unwrap_or(0);
        let open = number
            .checked_sub(1)
            .and_then(|n| self.open.get(n))
            .cloned();
        let all = match open.ok_or_else(|| format!("nothing has the number {number}"))? {
            Open::Registers => {
                return Ok(object([("variables", registers(core).into())]));
            }
            Open::Locals(call) => debug.variables(core, call),
            Open::Globals => debug.globals(),
            Open::Value(value) => debug.parts(core, &value),
        };
        let start = args.get("start").number().unwrap_or(0);
        let count = args.get("count").number().filter(|&n| n > 0);
        let all = all
            .into_iter()
            .skip(start)
            .take(count.unwrap_or(MOST).min(MOST));
        let shown: Vec<_> = all
            .map(|(name, value)| {
                let mut members = vec![("name".to_owned(), name.into())];
                members.extend(self.show(debug, core, value, "value"));
                Json::Object(members)
            })
            .collect();
        Ok(object([("variables", shown.into())]))
    }

    /// A value, its type, where it is, and a number if it can be opened.
    fn show(
        &mut self,
        debug: &Debug,
        core: &Core,
        value: Value,
        name: &str,
    ) -> Vec<(String, Json)> {
        let parts = debug.parts(core, &value);
        let mut members = vec![
            (name.to_owned(), debug.text(core, &value, LONG).into()),
            ("type".to_owned(), debug.type_name(&value).into()),
        ];
        if let Some(at) = value.address() {
            members.push(("memoryReference".to_owned(), hex(at)));
        }
        let indexed = parts.first().is_some_and(|(name, _)| name.starts_with('['));
        if indexed && parts.len() > PART {
            members.push(("indexedVariables".to_owned(), parts.len().into()));
        }
        let number = if parts.is_empty() {
            0.into()
        } else {
            self.number(Open::Value(value))
        };
        members.push(("variablesReference".to_owned(), number));
        members
    }

    fn evaluate(&mut self, args: &Json, machine: &dyn Machine) -> Result<Json, String> {
        let (debug, core) = machine.stopped().ok_or(NOT_STOPPED)?;
        let text = args.get("expression").text().unwrap_or_default();
        let call = args.get("frameId").number().unwrap_or(1).saturating_sub(1);
        let value = debug.evaluate(core, call, text)?;
        Ok(Json::Object(self.show(debug, core, value, "result")))
    }
}

fn set_breakpoints(args: &Json, machine: &mut dyn Machine) -> Json {
    let path = args.get("source").get("path").text().unwrap_or_default();
    let path = plain(Path::new(path));
    let mut debug = machine.debug();
    let file = debug.as_ref().and_then(|debug| {
        let program = &debug.program;
        let mut files = program.files().iter();
        let own = files.find(|file| plain(file) == path && program.file(file).is_some())?;
        program.file(own)
    });
    if let (Some(debug), Some(file)) = (&mut debug, file) {
        debug.clear(file);
    }
    let one = |wanted: &Json| {
        let line = wanted.get("line").number().unwrap_or(0);
        let found = match (&mut debug, file) {
            (Some(debug), Some(file)) => debug.stop_at(file, line),
            (None, _) => Err(NOT_OPEN.to_owned()),
            (_, None) => Err("this file has no code in the program".to_owned()),
        };
        match found {
            Ok(stop) => object([
                ("id", stop.id.into()),
                ("verified", true.into()),
                ("line", stop.line.into()),
            ]),
            Err(text) => object([
                ("verified", false.into()),
                ("line", line.into()),
                ("message", text.into()),
            ]),
        }
    };
    let found: Vec<_> = args.get("breakpoints").list().iter().map(one).collect();
    object([("breakpoints", found.into())])
}

fn stack(args: &Json, machine: &dyn Machine) -> Result<Json, String> {
    let (debug, core) = machine.stopped().ok_or(NOT_STOPPED)?;
    let calls = debug.calls(core);
    let mut frames: Vec<_> = calls
        .iter()
        .enumerate()
        .map(|(n, call)| {
            let path = debug.path(call.file);
            let name = path.file_name().unwrap_or_default().to_string_lossy();
            let source = [
                ("name", name.into_owned().into()),
                ("path", path.display().to_string().into()),
            ];
            object([
                ("id", (n + 1).into()),
                ("name", debug.describe_call(core, n).into()),
                ("source", object(source)),
                ("line", call.line.into()),
                ("column", 1.into()),
            ])
        })
        .collect();
    if frames.is_empty() {
        // It is in no code that has a source.
        frames.push(object([
            ("id", 1.into()),
            ("name", format!("${:04X}", core.pc).into()),
            ("line", 0.into()),
            ("column", 0.into()),
        ]));
    }
    let total = frames.len();
    let start = args.get("startFrame").number().unwrap_or(0);
    let levels = args.get("levels").number().filter(|&n| n > 0);
    let frames: Vec<_> = frames
        .into_iter()
        .skip(start)
        .take(levels.unwrap_or(total))
        .collect();
    Ok(object([
        ("stackFrames", frames.into()),
        ("totalFrames", total.into()),
    ]))
}

/// Reads main memory as it is, so no device notices.
fn read_memory(args: &Json, core: &Core) -> Result<Json, String> {
    let text = args.get("memoryReference").text().unwrap_or_default();
    let at = text
        .strip_prefix("0x")
        .and_then(|digits| i64::from_str_radix(digits, 16).ok());
    let at = at.ok_or_else(|| format!("no address: {text}"))?;
    let offset = args.get("offset").integer().unwrap_or(0);
    let count = args.get("count").number().unwrap_or(0);
    let size = core.memory.len();
    let start = usize::try_from(at.saturating_add(offset))
        .unwrap_or(size)
        .min(size);
    let end = start.saturating_add(count).min(size);
    Ok(object([
        ("address", format!("0x{start:04X}").into()),
        ("data", base64(&core.memory[start..end]).into()),
        ("unreadableBytes", (count - (end - start)).into()),
    ]))
}
