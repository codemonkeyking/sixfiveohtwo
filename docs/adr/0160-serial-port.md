# 160. A serial port on TCP, off by default

Date: 2026-12-26

## Status

Accepted

## Context

[hardware.md](../hardware.md) reserved the slot `$08F0` for a serial line. Programs could reach the operator and the mounted root, and nothing else.

## Decision

- **The registers and status bits of a 6551** at `$08F0`–`$08F3`: data, status, command and control. Status bit 3 tells of a byte, 4 of room, 5 that nobody is connected, 6 that no line is attached. The last two registers only read back; TCP has no baud rate.
- **`six -serial host:port` calls an address, `-serial :port` waits for callers** on the loopback address only, one after the other. The owner chose this over a pseudo-terminal and over programs that name the address themselves: without the option no program reaches the network. A failed call ends the run before it starts.
- **No IRQ.** The ROM's handler acknowledges the timer only, and would never leave for a line it does not know.
- **`/dev/serial`** is a file with the bytes as they are, and a target of `<` and `>` with text as in files. Reading waits for a byte and ends when the other side hangs up. Writing waits for room. Ctrl+C ends either.
- **`Serial` is a shared handle** with one byte of look-ahead, for the chip, the files and the redirects. The host attaches a `Line` to it.
- **`crates/serial` is the line over TCP**, with the standard library only: one thread reads, one writes, and each way 64 KB can wait. TCP slows a faster sender down. At the end of a run it waits up to two seconds until all is sent.
- **`/bin/term`** shows what comes in and sends what is typed.

## Consequences

- `sh < /dev/serial > /dev/serial` gives the caller a shell, with all that the root holds. Nothing asks for a name, which is why only this computer can call.
- A run with a line does not repeat exactly, as one with a keyboard does not.
- A session with `-cycles` that waits for a byte goes on until one comes or the other side hangs up, because no cycles pass.
- The other side has to keep its end open: a client that closes its sending half, as `nc -N` does, has hung up.
- The ROM did not change.
