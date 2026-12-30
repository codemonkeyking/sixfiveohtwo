# Design

## Context

- `doinst()` in `examples/src/asm/enc.c` refuses a branch that grows and has no operand, with `(grows && mode == M_IMP)`. The host has no such case: it looks the empty target up and fails.
- Both assemblers have one place that turns "no value" into a message: `value()` in `encode.rs` and `mustvalue()` in `enc.c`.

## Goals / Non-Goals

**Goals:** the same message from both, one that says what is wrong.

**Non-Goals:** `JMP` or `LDA` alone stay `unknown mnemonic`, because they lack that mode. `LDA <` and `LDA ,X` have some text and stay `undefined label`, with that text.

## Decisions

- **`missing value` comes from `value()` and `mustvalue()`**, when the text is empty. So branches, `#` and `.byte` get it at once, and the two cannot differ.
- **The condition in `doinst()` goes.** Pass 1 of `asm` then gives such a branch its long form, as it does for any target that no label can be, and pass 2 refuses it, as the host does.
- **The message has no text behind it**, as there is no offending value. `asm` prints file and line.
- **The fixed lines run before the random ones** in `odd_lines_are_refused_as_on_the_host`, through the same comparison. The random lines of a seed stay as they were.
- Rejected: only dropping the condition. Both would agree, but on `undefined label: ` with nothing behind it.
- Rejected: `missing target` for branches alone. It needs a check of its own in each assembler, and leaves `LDA #` as it is.

The change was tried in a copy. The tests of `random` pass with seeds 1, 2, 23 and 33 and with 19 fixed lines, and those of `crates/assemble` pass. `asm` has 31,742 bytes instead of 31,708, and no other image changes.

## Risks / Trade-offs

- [Something may look for the old words] → no test, spec or feature has `undefined label: ` with nothing behind it.
