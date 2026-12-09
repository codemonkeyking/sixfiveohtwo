# Design

## Context

See proposal.md Why. Colon deposit in `rom/monitor.asm` parses hex bytes only. Assemble yields `$28 = 6`; the host encodes and currently prints a `D` listing then returns to `*`. `assemble.js` already encodes NMOS lines. Bare digits in `assemble.js` are decimal. The monitor image must end at or before `$F7EF`. Operator shadow is `$2F`–`$36`. Dump uses `$22`/`$23`.

## Goals / Non-Goals

**Goals:**

- Firmware recognizes a colon mnemonic; the host encodes and still emits through `COUT`.
- Successful assemble echoes bytes and stays in line-entry at the next address.
- Hex deposits (`800: A9 42`) stay byte pokes with no listing and do not open line-entry.
- Prompt operands are hex, matching the rest of the monitor.

**Non-Goals:**

- A 6502 assembler in the monitor image.
- Labels, macros, `* =`, `.byte`, or more than one instruction per line.
- A separate `A addr` command.
- Changing file `assemble.js` decimal literals for `.asm` sources.
- Opening line-entry from a hex byte deposit.

## Decisions

1. **Reuse `addr:` rather than `A addr`.** Deposit already names the write address. Bare `LDA #01` stays invalid unless line-entry is open.

2. **Hex first, then yield `$28 = 6`.** A complete hex-byte list pokes in firmware. Any other nonempty colon payload stores the address in `$29`/`$2A` and `JSR YIELD` with `$28 = 6`. Empty `800:` still errors in ROM.

3. **Host wraps `assemble`.** Build `* = $<addr>\n<instruction>` after rewriting operand numbers so hex digits without `$` get a `$`. One 3-letter mnemonic, or in continue mode a hex-byte list. On throw, print invalid-command through `COUT`, write nothing, clear continue. On success, print `$addr: ` plus hex bytes (no mnemonic), CR, then `$next: ` with no `*`. Store `next` in `$20`/`$21` (little-endian) and set `$1F` nonzero. Mirror in `handleLine` and `startSession`.

4. **Continue loop.** `monitor:` skips `JSR prompt` when `$1F` is nonzero. `get_line` still reads into `$0200`. Empty line (`$3B = 0`) clears `$1F` and returns (next loop prints `*`). A nonempty line with no `addr:` copies `$20`/`$21` into `$29`/`$2A` and yields 6 with the whole line as payload (mnemonic or hex). `handleLine` must not clear `$1F` and must start at `$F000` so a second call of `RTS` deposits at the continued address.

5. **Do not teach `assemble.js` hex-default numbers.** File sources keep decimal bare digits.

6. **ADR 0037** for the parse/encode split and line-entry. CPU stays free of the assembler.

## Risks / Trade-offs

- [ROM still grows] → Continue is skip-prompt plus empty-line; keep the image-end test.
- [`#10` means `$10` at the prompt and 10 in a file] → Document in README; rewrite only the monitor payload.
- [`handleLine` always sets `pc = $F000`] → Skip `*` in firmware from `$1F`; do not reset `$1F` in `handleLine`.
- [Operator types `R` in continue] → Treated as a payload, not registers; empty line first.

## Migration Plan

Additive on the existing yield 6 path. Rollback is revert continue flag and restore the `D` listing echo.

## Open Questions

None.
