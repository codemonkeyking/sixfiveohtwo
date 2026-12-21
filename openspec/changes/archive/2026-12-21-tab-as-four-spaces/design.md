# Design

## Context

COUT at `$FDED` in `rom/kernal.asm` already has a three-way branch: redirected output goes straight to STDPUT (line 603–606), `$0D` goes to `cout_cr`, `$08` goes to `cout_bs`, and everything else falls through to CHROUT. The shell's `getline` in `rom/shell.asm` (line 1196) drops control characters below `$20` at line 1214. See proposal.md for motivation.

## Goals / Non-Goals

**Goals:**
- Tab (`$09`) renders as aligned spaces everywhere COUT draws to the screen: the monitor, shell, `cat`, `more`, and user programs.
- Tab in the shell line editor inserts spaces into the buffer so the command the shell parses contains spaces, not a tab byte.

**Non-Goals:**
- Configurable tab width (fixed at 4).
- Tab completion in the shell (a future feature; this change only inserts spaces).
- Changes to vi (already implemented).
- Changing CHROUT (`$FFD2`); it still writes `$09` as a glyph.

## Decisions

### 1. Expand in COUT, not in CHROUT

**Choice:** Add the `$09` branch to COUT (`$FDED`), after the redirect check, alongside `$0D` and `$08`.

**Why:** COUT is the semantic output routine; CHROUT is the raw cell writer. Return and Backspace already follow this pattern. Programs that want the literal glyph at code point 9 can call CHROUT directly.

**Alternative:** Expand in CHROUT. Rejected because it would make it impossible to write the raw glyph, and it breaks the existing COUT/CHROUT split where COUT adds cursor semantics.

### 2. Compute spaces with AND #3 / EOR #3

**Choice:** `count = (column AND 3) EOR 3 + 1`, giving 4 at a multiple of 4, 3 at column mod 4 = 1, etc. This is the same formula vi uses at `ik_tab` (line 1318–1323).

**Why:** Minimal code and no lookup table. The 6502 AND/EOR sequence is 6 bytes and needs no branch.

### 3. Loop CHROUT for each space

**Choice:** Push A (the tab byte) and the count, then loop calling CHROUT with `$20` for each space. Pop A before returning.

**Why:** Reusing CHROUT means each space gets the current packed color, advances the cursor, wraps at column 80, and scrolls at the bottom row—all existing behavior. No duplication.

### 4. Shell getline: insert spaces, not a tab byte

**Choice:** When `getline` sees `$09`, compute the same 1–4 count based on SHLEN mod 4 (the buffer position tracks the screen column since the shell has no horizontal scroll), insert that many `$20` bytes into the buffer and echo them via `out`.

**Why:** The shell tokenizer splits on spaces. A literal `$09` would be treated as part of a word, which would break command parsing.

**Alternative:** Let COUT handle the tab and put `$09` in the buffer. Rejected because tokenize and argument parsing only split on spaces and NUL.

### 5. Buffer overflow: skip the tab silently

**Choice:** If SHLEN + count would exceed 254, ignore the tab (same as `getline` ignoring a character when the buffer is full).

**Why:** Matches the existing overflow behavior at line 1217.

## Risks / Trade-offs

- **ROM size:** The COUT tab branch adds ~15 bytes. The `getline` tab branch adds ~20 bytes. Both are well within the available ROM space between COUT and WAIT (`$FDED`–`$FCA8` has room, though addresses grow downward; in practice the assembler places code and the kernal has slack).
- **Column tracking in getline:** `getline` uses SHLEN (characters in the buffer) as the column. This is correct because the shell prompt sets the cursor position and the buffer starts at column 0 of the input area—but only because every character in the buffer is exactly one column wide and there is no horizontal scroll. This assumption already holds for all existing input.
