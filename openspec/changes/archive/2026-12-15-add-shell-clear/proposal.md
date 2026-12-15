## Why

The shell has no way to clear a screen full of output short of leaving it and coming back. A `clear` built-in is the usual Linux command for this.

## What Changes

- `rom/shell.asm` gains a `clear` built-in beside `cd`, `ls`, `cat`, `rm`, `more`. It blanks the text page with the kernal CLS and returns to the prompt on row 0.
- While output is redirected to a file or a pipe (ADR 0068), `clear` writes nothing and does not touch the screen.
- ADR 0079 is not needed: this adds one built-in to an existing ROM and changes no decision. Update the shell docs and the deck instead.

## Capabilities

### New Capabilities
- None.

### Modified Capabilities
- `os-shell`: adds the `clear` built-in.

## Impact

- `rom/shell.asm` (name table, `btab`, new `b_clear`), `rom/firmware_test.go` or the shell tests, a Godog scenario in `features/`.
- Docs: the shell header comment in `rom/shell.asm`, deck slides `os` and `next`.
