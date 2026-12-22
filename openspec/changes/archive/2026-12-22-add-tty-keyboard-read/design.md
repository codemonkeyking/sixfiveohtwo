# Design

## Context

Syscalls run in the Go host (`internal/monitor/osreq.go`) while the 6502 waits. `osfs.FS` already reaches the screen through a `Screen func(b byte)` hook. The keyboard device (`internal/keyboard`) offers a blocking `Fill` and a non-blocking `TryFill` that store a key at `$27`.

## Goals / Non-Goals

**Goals:** `/dev/tty` reads return typed keys; `osfs` stays testable without a session.

**Non-Goals:** echo, line editing, a raw-mode flag, reading `/dev/stdin` from the keyboard, new syscalls or I/O registers.

## Decisions

- Add `FS.Key func(wait bool) (b byte, ok bool)`, set by the monitor from the keyboard device. `osfs` does not import `keyboard`. `ok` false means no key now (`wait` false) or input ended.
- `readDev("tty")` blocks for the first key (`wait` true), then takes more keys without waiting until the buffer is full or none are ready. A nil `Key` or an ended input returns 0 bytes, so existing behavior holds without a keyboard.
- No echo: the program draws what it wants, as with `RDKEY`.
- Keys bypass `$27` so a pending latch value is untouched.

## Risks / Trade-offs

- A blocking read cannot be interrupted except by Ctrl+C, which ends input and returns 0 bytes.
- Return arrives as `$0D`, matching `RDKEY`, not LF.
