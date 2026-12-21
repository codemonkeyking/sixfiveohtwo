# Design

## Context

`parseNumber` (Go) and `number` (mini-C in `examples/src/asm/enc.c`) read `$hex` or decimal only. Both `stripComment` (Go) and `progline` (`read.c`) toggle on `"` so `;` inside a string is kept.

## Goals / Non-Goals

**Goals:** one literal form, identical in both assemblers.
**Non-Goals:** escapes (`'\n'`), multi-character literals, `'c'+n` beyond what `value+offset` already allows.

## Decisions

- A literal is exactly three bytes: quote, printable ASCII (`$20`–`$7E`), quote. No escapes, so `'''` is the quote character and no rule is needed for it.
- Comment stripping tracks `"` and `'` independently: a `'` outside a string that is followed by a character and a closing `'` is skipped as a unit. This keeps `;` and `"` inside literals safe while a stray `'` in a comment is harmless, since the comment ends the line first.
- Mnemonic and operand splitting runs on the stripped line, so literals reach `parseNumber`/`number` intact. Spaces (`' '`) must survive operand whitespace trimming; the tasks check this.

## Risks / Trade-offs

- Whitespace splitting could break `' '` or `','` (the `.byte` list comma); both parsers need a literal-aware split. A shared scenario covers both.
- Native `asm` code size grows slightly; its image must still fit its overlay budget.
