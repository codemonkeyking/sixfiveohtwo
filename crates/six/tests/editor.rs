//! An editor debugs programs of the shell over a real connection (ADR 0192).
mod common;

use std::io::{ErrorKind, PipeWriter, Read, Write, pipe};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::thread;
use std::time::{Duration, Instant};

use common::*;
use six_dap::json::Json;
use six_dap::wire::{Messages, frame};
use six_testroot::{Root, install_compiler};

const LOOPS: &str = "#include <stdio.h>
int twice(int n)
{
    return n + n;
}
int main(int argc, char* argv[])
{
    int n = twice(argc);
    printf(\"%d %s\\n\", n, argv[1]);
    return n;
}
";
const WAITS: &str = "#include <six.h>
int main(void)
{
    unsigned char c;
    c = k_rdkey();
    return c;
}
";
const ASM: &str = "* = $0A00\nmain:\n  LDX #2\n  JSR sub\n  RTS\nsub:\n  INX\n  RTS\n";

/// After so long without what a test waits for, it fails (ADR 0193).
const PATIENCE: Duration = Duration::from_secs(20);

struct Client {
    stream: TcpStream,
    messages: Messages,
    seq: usize,
    root: String,
}

impl Client {
    fn connect(port: u16, root: &str) -> Self {
        let stream = TcpStream::connect(("127.0.0.1", port)).unwrap();
        stream.set_read_timeout(Some(PATIENCE)).unwrap();
        Client {
            stream,
            messages: Messages::default(),
            seq: 0,
            root: root.into(),
        }
    }

    fn next(&mut self) -> Json {
        let mut block = [0; 4096];
        loop {
            if let Some(message) = self.messages.take().unwrap() {
                return message;
            }
            let n = self.stream.read(&mut block).unwrap();
            assert!(n > 0, "the connection has ended");
            self.messages.push(&block[..n]);
        }
    }

    /// Sends a request and gives its answer.
    fn ask(&mut self, command: &str, args: &str) -> Json {
        self.seq += 1;
        let args = args.replace('\'', "\"").replace("ROOT", &self.root);
        let text = format!(
            "{{\"seq\":{},\"type\":\"request\",\"command\":\"{command}\",\"arguments\":{args}}}",
            self.seq
        );
        let message = Json::parse(text.as_bytes()).unwrap();
        self.stream.write_all(&frame(&message)).unwrap();
        loop {
            let answer = self.next();
            if answer.get("request_seq").number() == Some(self.seq) {
                return answer;
            }
        }
    }

    /// Waits for an event and gives its body.
    fn event(&mut self, name: &str) -> Json {
        loop {
            let message = self.next();
            if message.get("event").text() == Some(name) {
                return message.get("body").clone();
            }
        }
    }

    fn stopped(&mut self) -> String {
        self.event("stopped").get("reason").text().unwrap().into()
    }

    /// Waits until the line of the shell has so many characters.
    /// `data` is that number as the protocol encodes a byte.
    fn wait_typed(&mut self, data: &str) {
        let start = Instant::now();
        while start.elapsed() < PATIENCE {
            let answer = self.ask("readMemory", "{'memoryReference':'0xB0','count':1}");
            if answer.get("body").get("data").text() == Some(data) {
                return;
            }
        }
        panic!("the shell has not read the keys");
    }

    /// Launches a program once the shell is ready.
    fn launch(&mut self, args: &str) -> Json {
        self.ask("initialize", "{}");
        let start = Instant::now();
        while start.elapsed() < PATIENCE {
            let answer = self.ask("launch", args);
            let text = answer.get("message").text();
            if text != Some("the shell is busy") {
                return answer;
            }
        }
        panic!("the shell is always busy");
    }

    /// Launches one with a breakpoint, and waits for the stop.
    fn stop_at(&mut self, file: &str, args: &str, line: usize) {
        let launch = format!("{{'program':'ROOT/{file}','args':{args}}}");
        let answer = self.launch(&launch);
        assert!(answer.get("success").is_true(), "{answer}");
        let points =
            format!("{{'source':{{'path':'ROOT/{file}'}},'breakpoints':[{{'line':{line}}}]}}");
        let answer = self.ask("setBreakpoints", &points);
        let point = &answer.get("body").get("breakpoints").list()[0];
        assert!(point.get("verified").is_true(), "{answer}");
        self.ask("configurationDone", "{}");
        assert_eq!(self.stopped(), "breakpoint");
    }

    fn line(&mut self) -> usize {
        let answer = self.ask("stackTrace", "{}");
        let frames = answer.get("body").get("stackFrames").list();
        frames[0].get("line").number().unwrap()
    }

    fn value(&mut self, text: &str) -> String {
        let answer = self.ask("evaluate", &format!("{{'expression':'{text}'}}"));
        let result = answer.get("body").get("result").text();
        result.unwrap_or_else(|| panic!("{answer}")).into()
    }
}

/// A port that is open from now on, so an editor can connect before the session
/// begins, and nobody else can take it.
fn open_port() -> (TcpListener, u16) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    (listener, port)
}

/// Runs a session while a thread is the editor and types. The session ends when
/// that returns. The result is the output.
fn session(edit: impl FnOnce(u16, &str, &mut PipeWriter) + Send + 'static) -> String {
    let files = [
        ("p.c", LOOPS),
        ("w.c", WAITS),
        ("s.asm", ASM),
        ("bad.c", "int x\n"),
    ];
    let root = Root::with_shell(&files);
    install_compiler(&root);
    let (listener, port) = open_port();
    let (reader, mut writer) = pipe().unwrap();
    let path = text(root.path()).to_owned();
    let editor = thread::spawn(move || {
        edit(port, &path, &mut writer);
        writer.write_all(b"exit\n").unwrap();
    });
    let world = World::default();
    world.listener.set(Some(listener));
    let mut system = world.system();
    system.input = Box::new(reader);
    let debug = format!(":{port}");
    let args = [
        "-headless",
        "-nobeep",
        "-root",
        text(root.path()),
        "-debug",
        &debug,
    ];
    parse(&args).unwrap().unwrap().run(system).unwrap();
    if let Err(panic) = editor.join() {
        std::panic::resume_unwind(panic);
    }
    for made in ["p.img", ".p.asm", "p.asm"] {
        assert!(!root.exists(made), "{made}");
    }
    world.output()
}

#[test]
fn a_c_program_from_launch_to_its_end() {
    let out = session(|port, root, _| {
        let mut c = Client::connect(port, root);
        c.stop_at("p.c", "['x y']", 4);
        assert_eq!((c.line(), c.value("n")), (4, "2".into()));
        c.ask("stepOut", "{}");
        assert_eq!(c.stopped(), "step");
        assert_eq!(c.line(), 8);
        c.ask("next", "{}");
        c.stopped();
        assert_eq!(
            (
                c.line(),
                c.value("n"),
                c.value("argv[1]").contains("\"x y\"")
            ),
            (9, "4".into(), true)
        );
        c.ask("continue", "{}");
        assert_eq!(c.event("exited").get("exitCode").number(), Some(4));
        c.event("terminated");
        c.ask("disconnect", "{}");
    });
    assert!(out.contains("/p.c \"x y\"\n4 x y\n/$ "), "{out}");
}

#[test]
fn an_assembly_program_and_what_was_typed_before() {
    let out = session(|port, root, keys| {
        keys.write_all(b"half a li").unwrap();
        let mut c = Client::connect(port, root);
        c.wait_typed("CQ=="); // 9
        c.stop_at("s.asm", "[]", 7);
        assert_eq!(c.line(), 7);
        c.ask("stepIn", "{}");
        c.stopped();
        assert_eq!(c.line(), 8);
        c.ask("continue", "{}");
        c.event("terminated");
    });
    assert!(!out.contains("command not found"), "{out}");
}

#[test]
fn what_cannot_be_launched() {
    session(|port, root, keys| {
        let mut c = Client::connect(port, root);
        let mut refused = |program: &str| {
            let answer = c.launch(&format!("{{'program':'{program}'}}"));
            answer.get("message").text().unwrap().to_owned()
        };
        assert_eq!(refused("/etc/hosts"), "/etc/hosts is not in the root");
        assert!(refused("ROOT/none.c").ends_with("none.c is not in the root"));
        assert_eq!(refused("ROOT/bin/mcc"), "not a .c or .asm file");
        assert!(refused("ROOT/bad.c").contains("bad.c:"));
        keys.write_all(b"./w.c\n").unwrap();
        // Until the shell has read the line, a launch succeeds.
        let busy = loop {
            let answer = c.launch("{'program':'ROOT/w.c'}");
            if let Some(text) = answer.get("message").text() {
                break text.to_owned();
            }
            c.ask("disconnect", "{}");
            c = Client::connect(port, root);
        };
        assert_eq!(busy, "another program runs: ./w.c");
        keys.write_all(b"q").unwrap();
    });
}

/// A program that waits for a key can be paused, and goes on to wait.
#[test]
fn a_pause_while_it_waits_for_a_key() {
    session(|port, root, keys| {
        let mut c = Client::connect(port, root);
        // From this stop on it runs, and all that is left is the wait.
        c.stop_at("w.c", "[]", 5);
        c.ask("continue", "{}");
        c.ask("pause", "{}");
        assert_eq!(c.stopped(), "pause");
        assert_eq!(c.line(), 5);
        c.ask("continue", "{}");
        keys.write_all(b"A").unwrap();
        assert_eq!(c.event("exited").get("exitCode").number(), Some(65));
    });
}

#[test]
fn a_lost_connection_ends_the_program() {
    let out = session(|port, root, _| {
        let mut c = Client::connect(port, root);
        c.stop_at("p.c", "'x'", 4);
        c.stream.shutdown(Shutdown::Both).unwrap();
        drop(c);
        let mut next = Client::connect(port, root);
        next.stop_at("p.c", "'second'", 9);
        next.ask("disconnect", "{}");
    });
    assert_eq!(out.matches("stopped by the editor").count(), 2, "{out}");
}

#[test]
fn a_web_page_is_not_answered() {
    let out = session(|port, root, _| {
        let mut page = Client::connect(port, root).stream;
        page.write_all(b"POST / HTTP/1.1\r\nHost: localhost\r\n\r\n")
            .unwrap();
        let mut got = Vec::new();
        match page.read_to_end(&mut got) {
            Ok(_) => assert!(got.is_empty()),
            Err(err) => assert_eq!(err.kind(), ErrorKind::ConnectionReset),
        }
        Client::connect(port, root).stop_at("p.c", "'x'", 4);
    });
    assert_eq!(out.matches("p.c").count(), 2, "{out}");
}

#[test]
fn a_port_that_is_taken() {
    let root = Root::with_shell(&[("a.txt", "x")]);
    let taken = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = taken.local_addr().unwrap().port();
    let world = World::typing("exit\n");
    let args = [
        "-headless",
        "-root",
        text(root.path()),
        "-debug",
        &format!(":{port}"),
    ];
    let err = world.run(&args).err().unwrap();
    assert!(err.starts_with(&format!("-debug: port {port}: ")), "{err}");
    assert_eq!(world.output(), "");
}

/// The window is closed while the program is stopped.
#[test]
fn a_window_that_closes_ends_the_session() {
    let root = Root::with_shell(&[("p.c", LOOPS)]);
    install_compiler(&root);
    let (listener, port) = open_port();
    let world = World::windowed("");
    world.listener.set(Some(listener));
    let mut system = world.system();
    let (sender, windows) = std::sync::mpsc::channel();
    let open = system.open_window;
    system.open_window = Box::new(move || {
        let window = open();
        sender.send(window.clone().unwrap()).unwrap();
        window
    });
    let path = text(root.path()).to_owned();
    let editor = thread::spawn(move || {
        let window = windows.recv().unwrap();
        let mut c = Client::connect(port, &path);
        c.stop_at("p.c", "'x'", 4);
        window.close();
        assert_eq!(c.event("exited").get("exitCode").number(), Some(130));
    });
    let debug = format!(":{port}");
    let args = [
        "-nobeep",
        "-nosplash",
        "-root",
        text(root.path()),
        "-debug",
        &debug,
    ];
    parse(&args).unwrap().unwrap().run(system).unwrap();
    editor.join().unwrap();
}
