# 146. Search, replace and undo in vi

Date: 2026-12-25

## Status

Accepted

## Context

`vi` ([ADR 0059](0059-resident-vi-editor.md), [ADR 0065](0065-lightweight-os.md)) had no search, no replace and no undo, and deleted only characters and whole lines. It ended at `$18BF`, and its row buffers are at `$1F00`. Its text is a gap buffer in the lower half of aux bank 3, and every change goes through three routines.

## Decision

- **Undo is a copy of the whole text** in the upper half of bank 3. The first byte that a command changes makes the copy, with one memory-manager move of 32 KB, so a command that changes nothing keeps the older one. `u` swaps the halves, 256 bytes at a time through `IOBUF`, so a second `u` redoes. There is one level, as in the first vi. Rejected: a log of changes. It would be smaller, but each kind of change needs its own way back, and `:%s` needs any amount of room.
- **Search is for plain text within a line**, forward (`/`) and back (`?`), and goes on at the other end. It scans with a pointer and moves the gap only to a match. The text is kept at `$0280` for `n`, `N` and an empty `/`.
- **`:s` and `:%s` take `g`**, use the search's text when theirs is empty, and accept any punctuation as the separator, so that paths need no escapes. If the result does not fit, the copy for undo is put back.
- **`dw`, `d$`, `D`, `cw`, `c$`, `cc`, `C`** copy with the yank that was there and delete as much. `J` joins lines.
- Left out: regular expressions, `.`, `e` `f` `t`, `d` with any motion, and more levels of undo.

## Consequences

- `vi` ends at `$1CE8`, with 536 bytes free below its row buffers. A test keeps it there.
- Real hardware would stall for 32,768 reads and writes, about 64 ms at 1 MHz, at the first byte of a change.
- Bank 3 `$8000`–`$FFFF` is in use while `vi` runs. Nothing else is there then: the overlay segments of a program are loaded when it starts.
- After `u` the file counts as changed, also when it is as it was written.
