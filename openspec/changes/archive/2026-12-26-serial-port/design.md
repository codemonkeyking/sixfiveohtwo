# Design

## Context

The owner chose a TCP line that is off by default. Devices are served by the host through traits; `/dev` files get a `Console` for what they need of the session, and the standard-I/O port calls the mounted root without one.

## Goals / Non-Goals

**Goals:** bytes both ways, for programs that poll and for `<`, `>` and `cat`.

**Non-Goals:** baud rates, parity, an IRQ, telnet's options, encryption, more than one caller at a time, redialing.

## Decisions

**The register order and status bits of a 6551**: data, status, command, control. Bit 3 a byte is there, 4 there is room to send, 5 no carrier, 6 no line attached (DSR). Command and control read back and do nothing. A program for the chip that polls works.

**No IRQ.** The ROM's handler serves the timer only, and would run forever on a line it does not know.

**`-serial :port` listens on the loopback address only.** Whoever can connect can type into the program that reads the line. A caller after the first one is served when that one has hung up.

**A handle, `Serial`, is shared** by the registers, `/dev/serial` and redirects, with one byte of look-ahead, so none loses what another has seen.

**Waiting.** The registers never wait. `/dev/serial` and `<` wait for a byte and end when the caller hangs up; `>` waits for room. Ctrl+C ends a wait, which the host asks for 50 times a second.

**Text is converted as in files** for `<` and `>`: Return is LF on the line. `/dev/serial` opened as a file passes bytes as they are.

**Threads of the standard library** read and write the socket, with a queue of 64 KB each way. TCP slows a sender down when the queue is full. At the end six waits up to two seconds until all is sent.

## Risks / Trade-offs

- [A run with `-serial` does not repeat exactly] → so do runs with a keyboard; without the option nothing changes.
- [A headless session with `-cycles` can wait on the line for longer than its cycles] → documented; it ends when the other side hangs up.
