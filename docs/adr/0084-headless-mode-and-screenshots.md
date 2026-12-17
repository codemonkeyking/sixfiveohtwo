# 84. Headless mode and PNG screenshots

Date: 2026-12-16

## Status

Accepted

## Context

`go65` could be kept from opening a window only with `GO65_NO_WINDOW`. A `.asm` run with piped input then showed nothing of the screen, an endless program never exited, and no run left a picture behind.

## Decision

- `-headless` and `GO65_NO_WINDOW` both mean no window. A headless `.asm` run paints ANSI only when stdin and stdout are terminals; otherwise it prints the final text page as plain text.
- `-screenshot file.png` writes the screen once, when the run or session ends. `display.Snapshot` draws it from emulated memory with the standard library's `image/png`: text mode is 640×384 (the built-in 8×8 font with rows doubled, palette colors), bitmap mode 640×400 (the hires picture doubled).
- `-cycles n` ends a `.asm` run at the first host stop at or after n cycles. A cycle bound, unlike a timeout, leaves the same screen on every run.
- A monitor or shell session without a window clears the page first, as a window session does.

## Consequences

- Tests and tools can run `go65` and read what it shows. The binary still links Fyne, so Linux builds need the packages of ADR 0055.
- Screenshot letter shapes differ from the window's host font.
- There is no screenshot in the middle of a run; pipe input up to the state wanted.
- Ctrl+C in a terminal kills a file run before a screenshot is written.
