//! The serial line of the host: over TCP it calls an address, or waits for
//! callers on this computer (ADR 0160), and with a path it opens a serial device
//! (ADR 0201). Threads move the bytes between that and two queues, so the machine
//! waits only where it wants to.

mod device;

use std::collections::VecDeque;
use std::io::{self, Read, Write};
use std::net::{Ipv4Addr, Shutdown, SocketAddr, TcpListener, TcpStream};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use six_computer::serial::Line;

/// The bytes that wait each way. TCP slows down who sends more.
const QUEUE: usize = 1 << 16;
/// How long the end of a run waits until all is sent.
const FLUSH: Duration = Duration::from_secs(2);
/// How often a wait looks whether it is to stop.
const LOOK: Duration = Duration::from_millis(20);

#[derive(Default)]
struct State {
    incoming: VecDeque<u8>,
    outgoing: VecDeque<u8>,
    /// The writer has bytes that are not in the queue any more.
    writing: bool,
    /// Somebody is at the other end.
    connected: bool,
    /// The socket of the one who is connected, if it is one.
    peer: Option<TcpStream>,
    /// The other side has hung up, and no wait has told of it yet.
    hung_up: bool,
    /// The machine has ended.
    closed: bool,
}

#[derive(Default)]
struct Shared {
    state: Mutex<State>,
    changed: Condvar,
}

impl Shared {
    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn wait<'a>(&self, state: MutexGuard<'a, State>, most: Duration) -> MutexGuard<'a, State> {
        let waited = self.changed.wait_timeout(state, most);
        waited.unwrap_or_else(PoisonError::into_inner).0
    }

    /// Waits until the threads run, so that the first look finds the line
    /// connected.
    fn begun(&self) {
        let mut state = self.lock();
        while !state.connected && !state.hung_up {
            state = self.wait(state, LOOK);
        }
    }

    /// Serves a socket until the other side hangs up or the machine ends.
    fn serve(self: &Arc<Self>, stream: TcpStream) -> io::Result<()> {
        // A key is sent when it is pressed.
        stream.set_nodelay(true)?;
        stream.set_write_timeout(Some(LOOK))?;
        let (from, to) = (stream.try_clone()?, stream.try_clone()?);
        self.carry(from, to, Some(stream));
        Ok(())
    }

    /// Moves bytes until `from` ends or fails.
    fn carry(
        self: &Arc<Self>,
        mut from: impl Read,
        to: impl Write + Send + 'static,
        peer: Option<TcpStream>,
    ) {
        {
            let mut state = self.lock();
            if state.closed {
                return;
            }
            state.outgoing.clear();
            (state.connected, state.peer, state.hung_up) = (true, peer, false);
        }
        self.changed.notify_all();
        let shared = self.clone();
        let writer = thread::spawn(move || shared.write(to));
        self.read(&mut from);
        // This ends the writer too.
        let mut state = self.lock();
        state.connected = false;
        if let Some(peer) = state.peer.take() {
            let _ = peer.shutdown(Shutdown::Both);
        }
        state.hung_up = true;
        drop(state);
        self.changed.notify_all();
        let _ = writer.join();
    }

    fn read(&self, from: &mut impl Read) {
        let mut block = [0; 4096];
        loop {
            let n = match from.read(&mut block) {
                Ok(0) => return,
                Ok(n) => n,
                Err(err) if err.kind() == io::ErrorKind::Interrupted => continue,
                Err(_) => return,
            };
            let mut state = self.lock();
            while state.incoming.len() >= QUEUE && !state.closed {
                state = self.wait(state, LOOK);
            }
            state.incoming.extend(&block[..n]);
            drop(state);
            self.changed.notify_all();
        }
    }

    /// Writes all, however long the other side takes to read, unless the machine
    /// ends.
    fn write_all(&self, to: &mut impl Write, mut bytes: &[u8]) -> io::Result<()> {
        use io::ErrorKind::{Interrupted, TimedOut, WouldBlock};
        while !bytes.is_empty() {
            match to.write(bytes) {
                Ok(0) => return Err(io::ErrorKind::WriteZero.into()),
                Ok(n) => bytes = &bytes[n..],
                Err(err) if matches!(err.kind(), Interrupted | TimedOut | WouldBlock) => {
                    if self.lock().closed {
                        return Err(err);
                    }
                }
                Err(err) => return Err(err),
            }
        }
        Ok(())
    }

    fn write(&self, mut to: impl Write) {
        loop {
            let mut state = self.lock();
            state.writing = false;
            self.changed.notify_all();
            while state.outgoing.is_empty() {
                if !state.connected {
                    return;
                }
                state = self.wait(state, LOOK);
            }
            let bytes = Vec::from(std::mem::take(&mut state.outgoing));
            state.writing = true;
            drop(state);
            self.changed.notify_all();
            if self.write_all(&mut to, &bytes).is_err() {
                // The reader sees it too, and ends the call.
                let mut state = self.lock();
                if let Some(peer) = &state.peer {
                    let _ = peer.shutdown(Shutdown::Both);
                }
                (state.connected, state.writing) = (false, false);
                drop(state);
                self.changed.notify_all();
                return;
            }
        }
    }
}

/// Reports whether a wait is to stop.
pub type Stop = Box<dyn Fn() -> bool>;

/// A line to the other side.
pub struct Wire {
    shared: Arc<Shared>,
    /// Where it waits for callers.
    listens: Option<SocketAddr>,
    stop: Stop,
}

impl Wire {
    fn new(shared: Arc<Shared>, listens: Option<SocketAddr>) -> Self {
        Wire {
            shared,
            listens,
            stop: Box::new(|| false),
        }
    }

    /// Opens the serial device of a path.
    pub fn device(path: &str) -> Result<Self, String> {
        let both = device::open(path).and_then(|device| Ok((device.try_clone()?, device)));
        let (from, to) = both.map_err(|err| format!("{path}: {err}"))?;
        Ok(Wire::over(from, to))
    }

    /// Calls `host:port`, or waits for callers on this computer at `:port`.
    pub fn open(address: &str) -> Result<Self, String> {
        let shared = Arc::<Shared>::default();
        let (moves, mut listens) = (shared.clone(), None);
        if let Some(port) = address.strip_prefix(':') {
            let port: u16 = port
                .parse()
                .map_err(|_| format!("{address}: a port is 0 to 65535"))?;
            let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, port));
            let listener = listener.map_err(|err| format!("{address}: {err}"))?;
            listens = listener.local_addr().ok();
            thread::spawn(move || {
                for stream in listener.incoming().flatten() {
                    if moves.lock().closed {
                        return;
                    }
                    // A caller that is gone at once makes room for the next.
                    let _ = moves.serve(stream);
                }
            });
        } else {
            let stream = TcpStream::connect(address).map_err(|err| format!("{address}: {err}"))?;
            thread::spawn(move || moves.serve(stream));
            shared.begun();
        }
        Ok(Wire::new(shared, listens))
    }

    /// A line to what these read and write, until the reader ends or fails. A
    /// thread that still waits in either when the line is dropped stays there.
    pub fn over(from: impl Read + Send + 'static, to: impl Write + Send + 'static) -> Self {
        let shared = Arc::<Shared>::default();
        let moves = shared.clone();
        thread::spawn(move || moves.carry(from, to, None));
        shared.begun();
        Wire::new(shared, None)
    }

    /// Where it waits for callers, if it does.
    pub fn listens(&self) -> Option<SocketAddr> {
        self.listens
    }

    /// Has a wait end when `stop` says so.
    pub fn stop_when(&mut self, stop: impl Fn() -> bool + 'static) {
        self.stop = Box::new(stop);
    }
}

impl Line for Wire {
    fn send(&mut self, b: u8, wait: bool) {
        let mut state = self.shared.lock();
        // Nobody hears what is sent while nobody is there.
        while state.connected {
            if state.outgoing.len() < QUEUE {
                state.outgoing.push_back(b);
                break;
            }
            if !wait || (self.stop)() {
                break;
            }
            state = self.shared.wait(state, LOOK);
        }
        drop(state);
        self.shared.changed.notify_all();
    }

    fn receive(&mut self, wait: bool) -> Option<u8> {
        let mut state = self.shared.lock();
        loop {
            if let Some(b) = state.incoming.pop_front() {
                if state.incoming.len() + 1 == QUEUE {
                    self.shared.changed.notify_all();
                }
                return Some(b);
            }
            let calls = self.listens.is_none();
            if !wait || state.hung_up || (calls && !state.connected) || (self.stop)() {
                // A line that waits for callers waits for the next one.
                state.hung_up &= !wait;
                return None;
            }
            state = self.shared.wait(state, LOOK);
        }
    }

    fn connected(&mut self) -> bool {
        self.shared.lock().connected
    }

    fn has_room(&mut self) -> bool {
        self.shared.lock().outgoing.len() < QUEUE
    }
}

impl Drop for Wire {
    /// Waits until all is sent, and hangs up.
    fn drop(&mut self) {
        let end = Instant::now() + FLUSH;
        let mut state = self.shared.lock();
        while state.connected
            && (state.writing || !state.outgoing.is_empty())
            && Instant::now() < end
        {
            state = self.shared.wait(state, LOOK);
        }
        (state.closed, state.connected) = (true, false);
        if let Some(peer) = state.peer.take() {
            let _ = peer.shutdown(Shutdown::Both);
        }
        drop(state);
        self.shared.changed.notify_all();
        // The thread that waits for callers sees that it is over.
        if let Some(address) = self.listens {
            let _ = TcpStream::connect_timeout(&address, LOOK);
        }
    }
}
