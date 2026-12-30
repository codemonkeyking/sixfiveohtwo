//! The port to a model railroad (ADR 0201). It reads what comes over its line and
//! tells the processor only what is new, and builds what the processor asks for. The
//! line has either packets of Digital Command Control, each as a line of text such as
//! `81 F8 79`, or the bytes of a LocoNet. The processor need not know which.

use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;
use std::time::{Duration, Instant};

use six_dcc::{Packet, STOP, format, parse, read};
use six_loconet::{Message, Reader, TURNOUTS};

use crate::serial::Line;

/// Load: the bits below; store: take the next event.
pub const DCC_STAT: u16 = 0x08d0;
/// Load: what the event is, `DCC_TURNOUT`, `DCC_STOP` or `DCC_POWER`.
pub const DCC_KIND: u16 = 0x08d1;
/// Load: the number of the event, low and high; store: that for a command.
pub const DCC_NUM: u16 = 0x08d2;
/// The same for its value: 1 is closed, or on.
pub const DCC_VAL: u16 = 0x08d4;
/// Store: a command; load: 0, or `DCC_REFUSED`.
pub const DCC_CMD: u16 = 0x08d5;
/// Load: how many good packets or messages came, from 255 on to 0.
pub const DCC_COUNT: u16 = 0x08d6;
/// Load: how many were not good, up to 255.
pub const DCC_ERRORS: u16 = 0x08d7;
pub const DCC_LAST: u16 = 0x08df;

/// An event is there.
pub const DCC_EVENT: u8 = 0x80;
/// No line is attached.
pub const DCC_NO_LINE: u8 = 0x40;
/// Nobody is connected.
pub const DCC_NOBODY: u8 = 0x20;
/// All is sent, and there is room for more.
pub const DCC_ROOM: u8 = 0x10;
/// The line tells of the track power itself. Without this, power means that packets
/// come.
pub const DCC_TELLS: u8 = 0x08;

/// A turnout has moved, or is to move.
pub const DCC_TURNOUT: u8 = 1;
/// All engines stop at once.
pub const DCC_STOP: u8 = 2;
/// Only an event: the track power went on or off.
pub const DCC_POWER: u8 = 3;
/// Only a command: forgets the turnouts, the event, the counts and what has come so far.
pub const DCC_FORGET: u8 = 3;

/// Of a value: closed, and not thrown.
pub const DCC_CLOSED: u8 = 1;
/// Of the value of a command: the output goes on, and not off.
pub const DCC_ON: u8 = 2;
pub const DCC_REFUSED: u8 = 0xff;

/// So many bytes are read at a look at the status, so that it always ends.
const LOOK: usize = 4096;
/// Longer lines are no packets.
const LONGEST: usize = 200;

/// So many messages can wait for the ones before them.
const WAITING: usize = 64;
/// An echo that takes longer is lost.
const ECHO: Duration = Duration::from_millis(500);

#[derive(Clone, Copy, Default)]
struct Event {
    kind: u8,
    number: u16,
    value: u8,
}

/// What came, from either kind of line.
enum News {
    Power(bool),
    Stop,
    Turnout(u16, bool),
    /// Fills the time between others.
    Idle,
    Other,
}

/// What the line speaks.
enum Speech {
    /// Lines of text. This is the one so far, up to `LONGEST` and one more.
    Packets(String),
    Loconet(Loconet),
}

impl Default for Speech {
    fn default() -> Self {
        Speech::Packets(String::new())
    }
}

/// A LocoNet gives back each message that it was sent. Only then comes the next.
#[derive(Default)]
struct Loconet {
    reader: Reader,
    sent: Option<(Vec<u8>, Instant)>,
    waits: VecDeque<Vec<u8>>,
}

struct Fault;

impl Speech {
    /// The same kind of line from its beginning.
    fn anew(&self) -> Self {
        match self {
            Speech::Packets(_) => Speech::default(),
            Speech::Loconet(_) => Speech::Loconet(Loconet::default()),
        }
    }

    /// Takes a byte, and gives what is complete with it.
    fn take(&mut self, b: u8) -> Option<Result<News, Fault>> {
        match self {
            Speech::Packets(text) if b == b'\n' => packet(&std::mem::take(text)),
            Speech::Packets(text) => {
                if text.len() <= LONGEST {
                    text.push(b.into());
                }
                None
            }
            Speech::Loconet(loconet) => loconet.take(b),
        }
    }
}

fn packet(text: &str) -> Option<Result<News, Fault>> {
    if text.len() > LONGEST {
        return Some(Err(Fault));
    }
    let Ok(bytes) = parse(text) else {
        return Some(Err(Fault));
    };
    if bytes.is_empty() {
        return None;
    }
    let news = |packet| match packet {
        Packet::Idle => News::Idle,
        Packet::Stop => News::Stop,
        Packet::Turnout {
            number,
            closed,
            on: true,
        } => News::Turnout(number, closed),
        _ => News::Other,
    };
    Some(read(&bytes).map(news).map_err(|_| Fault))
}

impl Loconet {
    fn take(&mut self, b: u8) -> Option<Result<News, Fault>> {
        let Ok(message) = self.reader.take(b)? else {
            return Some(Err(Fault));
        };
        let bytes = self.reader.bytes();
        self.sent.take_if(|(sent, _)| sent == bytes);
        Some(Ok(match message {
            Message::Power(on) => News::Power(on),
            Message::Stop => News::Stop,
            Message::Turnout {
                number,
                closed,
                on: true,
            } => News::Turnout(number, closed),
            _ => News::Other,
        }))
    }

    /// Sends the next message, if it is time for it.
    fn go_on(&mut self, line: &mut dyn Line) {
        if !line.connected() {
            (self.sent, self.waits) = (None, VecDeque::new());
            return;
        }
        self.sent.take_if(|(_, when)| when.elapsed() >= ECHO);
        if self.sent.is_none()
            && line.has_room()
            && let Some(message) = self.waits.pop_front()
        {
            send(line, &message);
            self.sent = Some((message, Instant::now()));
        }
    }
}

fn send(line: &mut dyn Line, bytes: &[u8]) {
    for &b in bytes {
        line.send(b, true);
    }
}

struct State {
    line: Option<Box<dyn Line>>,
    speech: Speech,
    event: Option<Event>,
    /// Which turnouts are closed, as far as that is known.
    turnouts: Vec<Option<bool>>,
    power: Option<bool>,
    /// The last thing that came was a stop.
    stopped: bool,
    count: u8,
    errors: u8,
    number: [u8; 2],
    value: u8,
    result: u8,
}

impl Default for State {
    fn default() -> Self {
        State {
            line: None,
            speech: Speech::default(),
            event: None,
            turnouts: vec![None; usize::from(TURNOUTS)],
            power: None,
            stopped: false,
            count: 0,
            errors: 0,
            number: [0; 2],
            value: 0,
            result: 0,
        }
    }
}

impl State {
    /// Learns from what came, and gives what is new in it.
    fn hear(&mut self, heard: Result<News, Fault>) -> Option<Event> {
        let Ok(news) = heard else {
            self.errors = self.errors.saturating_add(1);
            return None;
        };
        self.count = self.count.wrapping_add(1);
        let stopped = self.stopped;
        self.stopped = match news {
            News::Stop => true,
            News::Idle => stopped,
            _ => false,
        };
        let (kind, number, value) = match news {
            News::Stop if !stopped => (DCC_STOP, 0, false),
            News::Power(on) if self.power.replace(on) != Some(on) => (DCC_POWER, 0, on),
            News::Turnout(number, closed) if self.learn(number, closed) => {
                (DCC_TURNOUT, number, closed)
            }
            _ => return None,
        };
        Some(Event {
            kind,
            number,
            value: value.into(),
        })
    }

    /// Reports whether that is new.
    fn learn(&mut self, number: u16, closed: bool) -> bool {
        self.turnouts[usize::from(number) - 1].replace(closed) != Some(closed)
    }

    /// Reads up to the next event, and has the line go on with what waits.
    fn look(&mut self) {
        for _ in 0..LOOK {
            if self.event.is_some() {
                break;
            }
            let Some(b) = self.line.as_mut().and_then(|line| line.receive(false)) else {
                break;
            };
            if let Some(heard) = self.speech.take(b) {
                self.event = self.hear(heard);
            }
        }
        if let (Some(line), Speech::Loconet(loconet)) = (&mut self.line, &mut self.speech) {
            loconet.go_on(line.as_mut());
        }
    }

    fn status(&mut self) -> u8 {
        self.look();
        let Some(line) = &mut self.line else {
            return DCC_NO_LINE | DCC_NOBODY;
        };
        let (tells, all_sent) = match &self.speech {
            Speech::Packets(_) => (false, true),
            Speech::Loconet(it) => (true, it.sent.is_none() && it.waits.is_empty()),
        };
        let bit = |on: bool, bit: u8| if on { bit } else { 0 };
        let there = line.connected();
        bit(self.event.is_some(), DCC_EVENT)
            | bit(!there, DCC_NOBODY)
            | bit(there && all_sent && line.has_room(), DCC_ROOM)
            | bit(tells, DCC_TELLS)
    }

    /// Carries a command out, and reports whether it could.
    fn command(&mut self, command: u8) -> bool {
        let number = u16::from_le_bytes(self.number);
        let (closed, on) = (self.value & DCC_CLOSED != 0, self.value & DCC_ON != 0);
        match command {
            DCC_TURNOUT => {
                let sent = self.turnout(number, closed, on);
                if sent && on {
                    self.learn(number, closed);
                }
                sent
            }
            DCC_STOP => {
                let bytes = match self.speech {
                    Speech::Packets(_) => format(&STOP).into_bytes(),
                    Speech::Loconet(_) => six_loconet::stop().to_vec(),
                };
                let sent = self.send_now(&bytes);
                // A LocoNet gives it back.
                self.stopped |= sent && matches!(self.speech, Speech::Loconet(_));
                sent
            }
            DCC_FORGET => {
                self.send_the_rest();
                if let Some(line) = &mut self.line {
                    while line.receive(false).is_some() {}
                }
                *self = State {
                    line: self.line.take(),
                    speech: self.speech.anew(),
                    ..State::default()
                };
                true
            }
            _ => false,
        }
    }

    fn turnout(&mut self, number: u16, closed: bool, on: bool) -> bool {
        let Speech::Loconet(loconet) = &mut self.speech else {
            let packet = six_dcc::turnout(number, closed, on);
            return packet.is_some_and(|packet| self.send_now(format(&packet).as_bytes()));
        };
        let message = six_loconet::turnout(number, closed, on);
        let (Some(line), Some(message)) = (&mut self.line, message) else {
            return false;
        };
        if !line.connected() || loconet.waits.len() >= WAITING {
            return false;
        }
        loconet.waits.push_back(message.to_vec());
        loconet.go_on(line.as_mut());
        true
    }

    fn send_now(&mut self, bytes: &[u8]) -> bool {
        let Some(line) = &mut self.line else {
            return false;
        };
        let can = line.connected() && line.has_room();
        if can {
            send(line.as_mut(), bytes);
        }
        can
    }

    /// Sends what waits without the echoes, as nobody will look for them. The output
    /// of a turnout must not stay on.
    fn send_the_rest(&mut self) {
        if let (Some(line), Speech::Loconet(loconet)) = (&mut self.line, &mut self.speech) {
            for message in loconet.waits.drain(..) {
                send(line.as_mut(), &message);
            }
        }
    }
}

/// The port. Clones share it.
#[derive(Clone, Default)]
pub struct Dcc(Rc<RefCell<State>>);

impl Dcc {
    /// Attaches a line with packets, or none. An old one ends.
    pub fn attach(&self, line: Option<Box<dyn Line>>) {
        self.begin(line, Speech::default());
    }

    /// Attaches a line to a LocoNet.
    pub fn attach_loconet(&self, line: Box<dyn Line>) {
        self.begin(Some(line), Speech::Loconet(Loconet::default()));
    }

    fn begin(&self, line: Option<Box<dyn Line>>, speech: Speech) {
        let state = &mut *self.0.borrow_mut();
        state.send_the_rest();
        *state = State {
            line,
            speech,
            ..State::default()
        };
    }

    pub(crate) fn load(&self, addr: u16) -> u8 {
        let state = &mut *self.0.borrow_mut();
        let event = state.event.unwrap_or_default();
        match addr {
            DCC_STAT => state.status(),
            DCC_KIND => event.kind,
            DCC_NUM => event.number.to_le_bytes()[0],
            0x08d3 => event.number.to_le_bytes()[1],
            DCC_VAL => event.value,
            DCC_CMD => state.result,
            DCC_COUNT => state.count,
            DCC_ERRORS => state.errors,
            _ => 0,
        }
    }

    pub(crate) fn store(&self, addr: u16, value: u8) {
        let state = &mut *self.0.borrow_mut();
        match addr {
            DCC_STAT => state.event = None,
            DCC_NUM => state.number[0] = value,
            0x08d3 => state.number[1] = value,
            DCC_VAL => state.value = value,
            DCC_CMD => {
                let done = state.command(value);
                state.result = if done { 0 } else { DCC_REFUSED };
            }
            _ => {}
        }
    }
}
