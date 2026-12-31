//! A conversation with an editor, about a program on a computer of its own (ADR
//! 0192).

use std::path::Path;

use six_assemble::{Options, assemble_overlays, listing};
use six_cc::Compiler;
use six_computer::{Computer, Devices, HostedOptions};
use six_cpu::{Core, Cpu, Stop};
use six_dap::Talk;
use six_dap::json::Json;
use six_debug::{Debug, Event, Go, Machine, Program};
use six_testroot::{Root, install_compiler, install_shell};

const SOURCE: &str = "struct node { int n; struct node* next; };
struct node first;
int big[300];
int add(int a, struct node* p)
{
    /* the sum */
    return a + p->n;
}
int main(void)
{
    int i;
    first.n = 5;
    for (i = 0; i < 2; ++i)
        big[i] = add(i, &first);
    return big[1];
}
";

/// A machine that runs a program as soon as it is asked to.
struct Desk {
    root: Root,
    computer: Computer,
    origin: u16,
    debug: Option<Debug>,
    stops: bool,
    log: Vec<String>,
    events: Vec<Event>,
    busy: bool,
}

impl Desk {
    fn new() -> Self {
        let root = Root::new(&[("p.c", SOURCE), ("other.c", "\n")]);
        install_shell(&root);
        install_compiler(&root);
        Desk {
            root,
            computer: Computer::new(),
            origin: 0,
            debug: None,
            stops: false,
            log: Vec::new(),
            events: Vec::new(),
            busy: false,
        }
    }

    fn path(&self) -> String {
        self.root.join("p.c").display().to_string()
    }

    fn run(&mut self, first: bool) {
        let debug = self.debug.as_mut().unwrap();
        let mut see = |cpu: &mut Cpu<Devices>| debug.see(&cpu.core);
        let mut options = HostedOptions {
            stop: Some(&mut see),
            ..HostedOptions::default()
        };
        let result = if first {
            self.computer.call(self.origin, &mut options)
        } else {
            self.computer.run_hosted(0, &mut options)
        };
        self.stops = result.stop == Stop::Break;
        self.events.push(if self.stops {
            Event::Stopped(debug.reason().unwrap())
        } else {
            Event::Ended(self.computer.cpu.core.memory[0xad])
        });
    }
}

impl Machine for Desk {
    fn open(&mut self, file: &Path) -> Result<(), String> {
        if self.busy {
            return Err("another program runs: vi".into());
        }
        let compiler = Compiler {
            root: self.root.path().to_owned(),
            ..Compiler::default()
        };
        let body = compiler
            .assembly_with_lines(&self.root.join(file.file_name().unwrap().to_str().unwrap()))?;
        let options = Options {
            dir: Some(self.root.path()),
            root: Some(self.root.path()),
            allow: None,
            ..Default::default()
        };
        let found = listing(&body, Path::new(""), &options).unwrap();
        let program = Program::new(found, &self.root.join("lib/mcc"));
        self.debug = Some(Debug::new(program));
        self.origin = assemble_overlays(&mut self.computer.cpu, &body, &options)
            .unwrap()
            .0;
        Ok(())
    }

    fn start(&mut self, arguments: &str, entry: bool) -> Result<(), String> {
        self.log.push(format!("start {arguments}"));
        if self.busy {
            return Err("another program runs: vi".into());
        }
        self.computer.cpu.core.memory[0x0600..0x0602].copy_from_slice(b"p\0");
        self.computer.cpu.core.memory[0xae..0xb0].copy_from_slice(&[1, 6]);
        let debug = self.debug.as_mut().unwrap();
        debug.start(self.origin);
        debug.go(if entry { Go::Entry } else { Go::On });
        self.run(true);
        Ok(())
    }

    fn debug(&mut self) -> Option<&mut Debug> {
        self.debug.as_mut()
    }

    fn core(&self) -> &Core {
        &self.computer.cpu.core
    }

    fn stopped(&self) -> Option<(&Debug, &Core)> {
        let debug = self.debug.as_ref().filter(|_| self.stops)?;
        Some((debug, &self.computer.cpu.core))
    }

    fn go(&mut self, how: Go) {
        self.debug.as_mut().unwrap().go(how);
        self.run(false);
    }

    fn pause(&mut self) {
        self.log.push("pause".into());
    }

    fn end(&mut self) {
        self.log.push("end".into());
        (self.debug, self.stops) = (None, false);
    }
}

struct Editor {
    talk: Talk,
    desk: Desk,
    seq: usize,
}

impl Editor {
    fn new() -> Self {
        Editor {
            talk: Talk::default(),
            desk: Desk::new(),
            seq: 0,
        }
    }

    /// Sends a request, and gives all that comes back, with the events of the
    /// machine.
    fn ask(&mut self, command: &str, args: &str) -> Vec<Json> {
        self.seq += 1;
        let args = args.replace('\'', "\"");
        let text = format!(
            "{{\"seq\":{},\"type\":\"request\",\"command\":\"{command}\",\"arguments\":{args}}}",
            self.seq
        );
        self.talk
            .take(&Json::parse(text.as_bytes()).unwrap(), &mut self.desk);
        for event in std::mem::take(&mut self.desk.events) {
            self.talk.tell(event);
        }
        let said = self.talk.said();
        let answer = &said[0];
        assert_eq!(answer.get("request_seq").number(), Some(self.seq));
        assert_eq!(answer.get("command").text(), Some(command));
        said
    }

    #[track_caller]
    fn body(&mut self, command: &str, args: &str) -> Json {
        let said = self.ask(command, args);
        assert!(said[0].get("success").is_true(), "{command}: {}", said[0]);
        said[0].get("body").clone()
    }

    #[track_caller]
    fn error(&mut self, command: &str, args: &str) -> String {
        let said = self.ask(command, args);
        assert!(!said[0].get("success").is_true(), "{command}: {}", said[0]);
        said[0].get("message").text().unwrap().to_owned()
    }

    /// The names of the events that a request leads to, with why it stopped.
    fn events(&mut self, command: &str, args: &str) -> Vec<String> {
        let said = self.ask(command, args);
        let events = said[1..].iter().map(|event| {
            let name = event.get("event").text().unwrap();
            let body = event.get("body");
            let more = body.get("reason").text().map(str::to_owned);
            let code = body.get("exitCode").number().map(|n| n.to_string());
            [name.to_owned()]
                .into_iter()
                .chain(more)
                .chain(code)
                .collect::<Vec<_>>()
                .join(" ")
        });
        events.collect()
    }

    fn launch(&mut self, more: &str) {
        let path = self.desk.path();
        self.ask("initialize", "{}");
        let events = self.events("launch", &format!("{{'program':'{path}'{more}}}"));
        assert_eq!(events, ["initialized"]);
    }

    fn breakpoints(&mut self, file: &str, lines: &str) -> Vec<Json> {
        let path = self.desk.root.join(file).display().to_string();
        let args = format!("{{'source':{{'path':'{path}'}},'breakpoints':[{lines}]}}");
        self.body("setBreakpoints", &args)
            .get("breakpoints")
            .list()
            .to_vec()
    }

    fn lines(&mut self) -> Vec<(String, usize)> {
        let body = self.body("stackTrace", "{'threadId':1}");
        let frames = body.get("stackFrames").list().iter();
        let frame = |frame: &Json| {
            let name = frame.get("name").text().unwrap();
            let name = name.split('(').next().unwrap().to_owned();
            (name, frame.get("line").number().unwrap())
        };
        frames.map(frame).collect()
    }

    fn variables(&mut self, reference: usize, more: &str) -> Vec<Json> {
        let args = format!("{{'variablesReference':{reference}{more}}}");
        self.body("variables", &args)
            .get("variables")
            .list()
            .to_vec()
    }
}

fn shown(all: &[Json]) -> Vec<String> {
    let one = |v: &Json| {
        format!(
            "{} = {}",
            v.get("name").text().unwrap(),
            v.get("value").text().unwrap()
        )
    };
    all.iter().map(one).collect()
}

fn reference(json: &Json) -> usize {
    json.get("variablesReference").number().unwrap()
}

#[test]
fn from_launch_to_the_end() {
    let mut e = Editor::new();
    e.launch(",'args':['a b','c']");
    let found = e.breakpoints("p.c", "{'line':6},{'line':99}");
    assert!(found[0].get("verified").is_true());
    assert_eq!(found[0].get("line").number(), Some(7));
    assert!(!found[1].get("verified").is_true());
    let other = e.breakpoints("other.c", "{'line':1}");
    assert_eq!(
        other[0].get("message").text(),
        Some("this file has no code in the program")
    );
    assert_eq!(e.events("configurationDone", "{}"), ["stopped breakpoint"]);
    assert_eq!(e.desk.log, ["start \"a b\" c"]);
    assert_eq!(e.lines(), [("add".to_owned(), 7), ("main".to_owned(), 14)]);
    assert_eq!(e.events("continue", "{}"), ["stopped breakpoint"]);
    assert_eq!(e.breakpoints("p.c", "").len(), 0);
    assert_eq!(e.events("stepOut", "{}"), ["stopped step"]);
    assert_eq!(e.lines(), [("main".to_owned(), 14)]);
    assert_eq!(e.events("next", "{}"), ["stopped step"]);
    assert_eq!(e.events("continue", "{}"), ["exited 6", "terminated"]);
    assert_eq!(e.error("next", "{}"), "the program is not stopped");
    e.ask("disconnect", "{}");
    assert!(e.talk.is_over());
    assert_eq!(e.desk.log.len(), 1, "it had ended by itself");
}

#[test]
fn entry_and_steps() {
    let mut e = Editor::new();
    e.launch(",'stopOnEntry':true,'args':'x  y'");
    assert_eq!(e.events("configurationDone", "{}"), ["stopped entry"]);
    assert_eq!(e.desk.log, ["start x  y"]);
    assert_eq!(e.lines()[0], ("main".to_owned(), 12));
    for (how, line) in [("next", 13), ("next", 14), ("stepIn", 7)] {
        assert_eq!(e.events(how, "{}"), ["stopped step"]);
        assert_eq!(e.lines()[0].1, line);
    }
}

#[test]
fn variables_open_step_by_step() {
    let mut e = Editor::new();
    e.launch("");
    e.breakpoints("p.c", "{'line':7}");
    e.ask("configurationDone", "{}");
    e.ask("continue", "{}");
    let scopes = e
        .body("scopes", "{'frameId':1}")
        .get("scopes")
        .list()
        .to_vec();
    let names: Vec<_> = scopes
        .iter()
        .map(|s| s.get("name").text().unwrap())
        .collect();
    assert_eq!(names, ["Locals", "Globals", "Registers"]);
    let locals = e.variables(reference(&scopes[0]), "");
    assert_eq!(shown(&locals)[0], "a = 1");
    assert_eq!(locals[1].get("type").text(), Some("struct node*"));
    let node = e.variables(reference(&locals[1]), "");
    assert_eq!(shown(&node), ["n = 5", "next = $0000"]);
    assert_eq!(reference(&node[1]), 0);
    let globals = e.variables(reference(&scopes[1]), "");
    assert_eq!(shown(&globals)[0], "first = {n = 5, next = $0000}");
    assert_eq!(globals[1].get("indexedVariables").number(), Some(300));
    let part = e.variables(reference(&globals[1]), ",'start':0,'count':2");
    assert_eq!(shown(&part), ["[0] = 5", "[1] = 0"]);
    let registers = shown(&e.variables(reference(&scopes[2]), ""));
    assert_eq!(registers.len(), 7);
    assert!(registers[4].starts_with("PC = $"), "{registers:?}");
    // Those of the caller.
    let scopes = e
        .body("scopes", "{'frameId':2}")
        .get("scopes")
        .list()
        .to_vec();
    assert_eq!(shown(&e.variables(reference(&scopes[0]), "")), ["i = 1"]);
    let value = e.body("evaluate", "{'expression':'p->n','frameId':1}");
    assert_eq!(value.get("result").text(), Some("5"));
    let value = e.body("evaluate", "{'expression':'i','frameId':2}");
    assert_eq!(value.get("result").text(), Some("1"));
    assert_eq!(
        e.error("evaluate", "{'expression':'i','frameId':1}"),
        "no variable i here"
    );
    // The numbers count for this stop only.
    let old = reference(&scopes[0]);
    e.ask("next", "{}");
    let error = e.error("variables", &format!("{{'variablesReference':{old}}}"));
    assert_eq!(error, format!("nothing has the number {old}"));
}

#[test]
fn memory_is_read_as_it_is() {
    let mut e = Editor::new();
    e.desk.computer.cpu.core.memory[0x0380..0x0385].copy_from_slice(b"Hello");
    let mut read = |at: &str, offset: i32, count: usize| {
        let args = format!("{{'memoryReference':'{at}','offset':{offset},'count':{count}}}");
        let body = e.body("readMemory", &args);
        let text = |name: &str| body.get(name).text().unwrap().to_owned();
        (
            text("address"),
            text("data"),
            body.get("unreadableBytes").number().unwrap(),
        )
    };
    let want = |at: &str, data: &str, not: usize| (at.to_owned(), data.to_owned(), not);
    assert_eq!(read("0x0380", 0, 5), want("0x0380", "SGVsbG8=", 0));
    assert_eq!(read("0x0382", -2, 4), want("0x0380", "SGVsbA==", 0));
    assert_eq!(read("0x0380", 0, 3), want("0x0380", "SGVs", 0));
    assert_eq!(read("0xFFFF", 0, 4).2, 3);
    assert_eq!(read("0x0380", 0, 0).1, "");
    assert_eq!(
        e.error("readMemory", "{'memoryReference':'x'}"),
        "no address: x"
    );
}

#[test]
fn what_cannot_be_done() {
    let mut e = Editor::new();
    assert_eq!(e.error("dance", "{}"), "no request dance");
    assert_eq!(e.error("launch", "{}"), "launch has no program");
    assert_eq!(
        e.error("configurationDone", "{}"),
        "no program has been launched"
    );
    assert_eq!(e.error("stackTrace", "{}"), "the program is not stopped");
    assert_eq!(e.error("pause", "{}"), "no program has been launched");
    let early = e.breakpoints("p.c", "{'line':7}");
    assert_eq!(
        early[0].get("message").text(),
        Some("no program has been launched")
    );
    let path = e.desk.path();
    e.desk.busy = true;
    let launch = format!("{{'program':'{path}'}}");
    assert_eq!(e.error("launch", &launch), "another program runs: vi");
    e.desk.busy = false;
    e.launch("");
    assert_eq!(
        e.error("launch", &launch),
        "a program has been launched already"
    );
    e.desk.busy = true;
    assert_eq!(
        e.events("configurationDone", "{}"),
        ["output", "terminated"]
    );
    // What is no request is not answered.
    e.talk.take(
        &Json::parse(b"{\"type\":\"response\"}").unwrap(),
        &mut e.desk,
    );
    e.talk.take(&Json::Null, &mut e.desk);
    assert!(e.talk.said().is_empty());
}

#[test]
fn leaving_ends_the_program() {
    let mut e = Editor::new();
    e.launch("");
    e.breakpoints("p.c", "{'line':7}");
    e.ask("configurationDone", "{}");
    e.ask("pause", "{}");
    e.talk.leave(&mut e.desk);
    e.talk.leave(&mut e.desk);
    assert_eq!(e.desk.log[1..], ["pause", "end"]);
    let mut e = Editor::new();
    e.launch("");
    assert_eq!(e.events("terminate", "{}"), ["terminated"]);
    assert_eq!(e.desk.log, ["end"]);
    e.talk
        .tell(Event::Crashed("stopped at $0380 (unknown)".into()));
    e.talk.tell(Event::Paused);
    let said = e.talk.said();
    assert_eq!(
        said[0].get("body").get("text").text(),
        Some("stopped at $0380 (unknown)")
    );
    assert_eq!(said[1].get("body").get("reason").text(), Some("pause"));
}

#[test]
fn a_caller_has_its_register_variables() {
    let source = "int one(int n)\n{\n    register int i = n;\n    return i + 1;\n}\n\
                  int main(void)\n{\n    register int i = 3;\n    return one(8) + i;\n}\n";
    let mut e = Editor::new();
    std::fs::write(e.desk.path(), source).unwrap();
    e.launch("");
    e.breakpoints("p.c", "{'line':4}");
    e.ask("configurationDone", "{}");
    let mut value = |frame: usize| {
        let args = format!("{{'expression':'i','frameId':{frame}}}");
        let value = e.body("evaluate", &args);
        value.get("result").text().unwrap().to_owned()
    };
    assert_eq!([value(1), value(2)], ["8", "3"]);
}
