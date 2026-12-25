# Design

## Context

The text is a gap buffer in the lower half of aux bank 3, seen at `$2000`–`$9FFF`. Every change goes through three routines: `insa`, `deln` and `delp`. The program is at `$0A00`–`$18BF` and may grow to `$1EFF`.

## Goals / Non-Goals

**Goals:** all accepted features below `$1F00`, with main memory `$2000`–`$9FFF` still untouched.

**Non-Goals:** regular expressions, undo of more than one change, `d` with any motion.

## Decisions

- **Undo is a copy of the whole buffer in the upper half of bank 3**, which nothing else uses while `vi` runs. The three routines take it before the first byte a command changes, so a command that changes nothing leaves it alone. The copy is one memory-manager move of 32 KB. `u` swaps the two halves a page at a time through `IOBUF`, so it is its own redo. Rejected: a log of changes, which is smaller but needs code for each kind of change and room for `:%s`.
- **Search scans with a pointer and does not move the gap** until it has found something. Bytes on either side of the gap keep their addresses while the cursor moves away from them, so the way there is simple.
- **Substitution moves the cursor through the text** and uses the search's compare. When the buffer is full it swaps the copy back.
- **The pattern is at `$0280`**, in the free half of the line buffer page. `:s` sets it too, as in vi.
- **Changes build on yanks:** `yw`, `y$` and `yy` fill the register, then as much is deleted.

## Risks / Trade-offs

- [On real hardware the 32 KB move takes 64 ms at 1 MHz, at the first byte of a change] → Accepted; the design stalls the CPU anyway.
- [After `u` the file counts as changed even if it is as on disk] → `:q!`, or `:w`.
