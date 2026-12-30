# Design

## Context

- A DCC packet is 3 to 6 bytes, of which the last is the exclusive or of the others. A command station repeats packets all the time, some 150 a second, and sends idle ones in between.
- A turnout has the packet `10AAAAAA 1aaaCDDR`: nine bits of address, of which three are turned over, on or off, one of four pairs, and closed or thrown. The formats were checked against the standards of the NMRA and against how JMRI numbers turnouts. No code was copied.
- `$08D0` was the last free slot in the lower half of the I/O page. `crates/serial` has a line over TCP that a device can use.

- **The PR4** is a USB interface to LocoNet, at 57,600 baud. A recording of two minutes from the owner's railroad, which is not in the repository, showed: a throttle sends a turnout with the output on, and off after 0.2 seconds; at power-on the command station sends four turnouts with the output off; slot data has the power in the byte `TRK`; at most 20 messages a second; and every checksum was good.
- An interface gives back each message that it was sent, as JMRI counts on too.

## Goals / Non-Goals

**Goals:** no part of a packet on the 6502; a codec that another project can take; everything works without a railroad.

**Non-Goals:** the hardware for the track; engines; a general library for model railroads.

## Decisions

- **Three layers.** `crates/dcc` has functions from bytes to a `Packet` and back, and `crates/loconet` the same for a `Message`. `crates/computer/src/dcc.rs` has the registers and the state of the turnouts. `tower` has rules and the page.
- **The device tells changes, not packets**, so the 6502 has a few events a second in place of 150 packets. It counts all good packets, and `tower` takes a count that stands still for a second as a track without power.
- **The path decides.** Only a device has a `/` in its address, and a device speaks LocoNet. Rejected: a flag for each kind of line, while there is one use for each.
- **The port paces what goes to LocoNet**: the next message after the echo, or after half a second. The buffer of the PR4 is not documented. This is in the port and not in `tower`, as it is about the line.
- **An own message that comes back is no event**, as the port knows that state already.
- **Text on the line.** Packets keep their borders, and a person can read and type them. Rejected: raw bytes, and JMRI's JSON server, which needs JMRI running and gives no engine that another throttle holds.
- **`tower` switches the output of a turnout off** after a tenth of a second. That is control, so it is on the 6502, and one list of 16 has it and the actions with `after`.
- **A look at the status reads 4,096 bytes at most**, so that it always ends.

## Risks / Trade-offs

- [Packets have not met a real track] → they are compared with bytes worked out by hand from the standard. The hardware comes later.
- [What the DCS210 does with a request for a turnout is not tried yet] → the owner is there for the first one (5.2). The echo was heard on 2026-12-29: each message came back within 0.01 seconds.
- [LocoNet is a trademark, and its document is for private use] → `NOTICE` says both, and no text, code or recording is in the repository.
- [DCC tells what was asked for, not what happened] → the documents say so.
- [Trains move without a person at the throttle] → `-s` for each run, no action that starts an engine, the space bar, and the limit of eight times. The documents say that it is no safety device.
