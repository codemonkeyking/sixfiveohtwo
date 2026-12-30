# 201. A port to a model railroad, for DCC packets and for LocoNet

Date: 2026-12-29

## Status

Accepted

## Context

The owner wants the machine to watch a model railroad and answer it. Trains and turnouts get their commands as packets of Digital Command Control, which the NMRA describes in [S-9.2](https://nmra-ja.readthedocs.io/en/latest/S-9.2-dcc-communications-standard.html) and [S-9.2.1](https://nmra-ja.readthedocs.io/en/latest/S-9.2.1-extended-packet-formats.html).

A first version read the messages of LocoNet, the bus of one maker, on the 6502, through the serial port. The owner wanted no decoding on the 6502, where it took most of the program and of its time, and at first only DCC packets. But their one connection to the railroad is a Digitrax PR4, a USB interface to LocoNet. It does not pass on the packets of the track, only the messages that they are made from. Later the owner wants an engine in Rust that replaces JMRI, as a project of its own.

## Decision

- **`crates/dcc` reads and builds packets, and `crates/loconet` messages of LocoNet.** Neither knows anything of the machine or of a line, and neither has dependencies, so another project can take them as they are.
- **The port hides which one it is.** Programs see the same registers. Only the track power differs: LocoNet tells of it, which `DCCTELLS` says, and with packets it means that packets come.
- **`six -dcc` with a path opens a serial device and speaks LocoNet**, at 57,600 baud. `stty` sets the device, as the standard library cannot and the workspace forbids `unsafe`. An ordinary file is refused.
- **On LocoNet a message waits for the echo of the one before**, up to half a second, and up to 64 wait. The stop of all engines waits for nothing. Turnouts that waited still move after it. When a program begins anew or the line ends, what waits goes out at once, so that no output of a turnout stays on.
- **A device at `$08D0`, the last free slot of the lower half, tells the processor what is new**: a turnout that moved, or a stop of all engines. A command moves a turnout or stops all engines. The device keeps the state of all 2,040 turnouts, drops repeats, idle packets and packets for others, and counts packets and errors.
- **With `host:port` the line has text**: a packet is a line of hex bytes with the check byte, such as `81 F8 79`, and `#` begins a comment. `six -dcc host:port` calls a TCP address and `-dcc :port` waits for callers, as `-serial` does.
- **Turnouts have the numbers of JMRI**: four for each decoder address, from 1, where the last bit of the packet is 1 for closed.
- **Engines are left out for now**, by the owner's wish. Packets for them are counted.

Rejected: the `serialport` crate, a dependency for one call; JMRI's JSON server as the other side, which needs JMRI running and gives no engine that another throttle holds; packets as raw bytes on the line, which have no beginning; and an event for each packet, some 150 a second, nearly all of them repeats.

## Consequences

- The PR4 works as it is. For packets there is no hardware for the other side yet; they come from tests, `nc` or a script.
- One program at a time can have the device: `six` and JMRI cannot share it. A PR4 that was left as a programmer hears nothing until JMRI has set it to be an interface.
- The power is not known until LocoNet tells of it: when it is switched, or when a throttle chooses an engine.
- LocoNet is described in the Personal Use Edition 1.0, for private use that is not commercial. `NOTICE` says so.
- The bits of a packet, with its preamble, are not here. They belong to that hardware.
- DCC tells what a command station asks for, not what happened. A turnout that is stuck is told as moved.
- DCC has no packets for sensors, and none that switches the track power off.
- A turnout is told when its state is new to the port. A program begins with `DCCNEW`, which forgets all states.
