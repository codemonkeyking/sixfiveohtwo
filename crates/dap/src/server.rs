//! The connection. A thread reads it, so that the machine never waits for it
//! but at a stop.

use std::io::{self, Read, Write};
use std::net::{Ipv4Addr, Shutdown, TcpListener, TcpStream};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread;
use std::time::Duration;

use six_debug::{Editor, Event, Machine};

use crate::json::Json;
use crate::talk::Talk;
use crate::wire::{Messages, frame};

/// How long an editor may take to read what is sent to it.
const PATIENCE: Duration = Duration::from_secs(2);

enum Input {
    /// Somebody has connected.
    Peer(TcpStream),
    Message(Json),
    Gone,
}

/// Opens a port. Nobody can reach it from another computer.
pub fn listen(port: u16) -> io::Result<TcpListener> {
    TcpListener::bind((Ipv4Addr::LOCALHOST, port))
}

/// Waits for editors at a port of this computer, one at a time.
pub struct Server {
    inputs: Receiver<Input>,
    peer: Option<TcpStream>,
    talk: Talk,
}

impl Server {
    /// Answers those who connect to a port that `listen` has opened.
    pub fn new(listener: TcpListener) -> Self {
        let (sender, inputs) = channel();
        thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                if read(stream, &sender).is_err() {
                    return; // the machine has ended
                }
            }
        });
        Server {
            inputs,
            peer: None,
            talk: Talk::default(),
        }
    }

    fn take(&mut self, input: Input, machine: &mut dyn Machine) {
        match input {
            Input::Peer(stream) => {
                self.peer = Some(stream);
                self.talk = Talk::default();
            }
            Input::Message(message) => self.talk.take(&message, machine),
            Input::Gone => self.leave(machine),
        }
        self.send();
        if self.talk.is_over() {
            self.leave(machine);
        }
    }

    /// Ends the connection, and the program that it launched.
    fn leave(&mut self, machine: &mut dyn Machine) {
        self.talk.leave(machine);
        if let Some(peer) = self.peer.take() {
            let _ = peer.shutdown(Shutdown::Both);
        }
    }

    fn send(&mut self) {
        for message in self.talk.said() {
            let sent = self
                .peer
                .as_mut()
                .map(|peer| peer.write_all(&frame(&message)));
            if let Some(Err(_)) = sent
                && let Some(peer) = self.peer.take()
            {
                // The thread sees it too, and says that it is gone.
                let _ = peer.shutdown(Shutdown::Both);
            }
        }
    }
}

/// Reads all that one connection sends. It fails when nobody listens any more.
fn read(mut stream: TcpStream, sender: &Sender<Input>) -> Result<(), ()> {
    let ready = stream.set_nodelay(true);
    let ready = ready.and_then(|()| stream.set_write_timeout(Some(PATIENCE)));
    let mut messages = Messages::default();
    let mut block = [0; 4096];
    // The machine hears of a connection with its first message.
    let mut writer = ready.and_then(|()| stream.try_clone()).ok();
    let mut known = false;
    while known || writer.is_some() {
        let n = match stream.read(&mut block) {
            Ok(0) => break,
            Ok(n) => n,
            Err(err) if err.kind() == io::ErrorKind::Interrupted => continue,
            Err(_) => break,
        };
        messages.push(&block[..n]);
        let wrong = loop {
            match messages.take() {
                Ok(Some(message)) => {
                    if let Some(writer) = writer.take() {
                        known = true;
                        sender.send(Input::Peer(writer)).map_err(drop)?;
                    }
                    sender.send(Input::Message(message)).map_err(drop)?;
                }
                Ok(None) => break false,
                Err(_) => break true,
            }
        };
        if wrong {
            break;
        }
    }
    let _ = stream.shutdown(Shutdown::Both);
    if known {
        sender.send(Input::Gone).map_err(drop)?;
    }
    Ok(())
}

impl Editor for Server {
    fn serve(&mut self, machine: &mut dyn Machine, most: Duration) {
        let first = if most.is_zero() {
            self.inputs.try_recv().ok()
        } else {
            self.inputs.recv_timeout(most).ok()
        };
        let mut next = first;
        while let Some(input) = next {
            self.take(input, machine);
            next = self.inputs.try_recv().ok();
        }
    }

    fn tell(&mut self, event: Event) {
        self.talk.tell(event);
        self.send();
    }
}
