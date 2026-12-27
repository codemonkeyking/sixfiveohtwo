# Proposal

## Why

A name with a space cannot be typed, `$` and `*` cannot be typed as text, and a script cannot decide what to do after a command failed.

## What Changes

- `'text'` is taken as it is. `"text"` still replaces `$NAME` and the special parameters, whose values then hold no wildcards. Quotes can stand in the middle of a word.
- `a && b`, `a || b` and `a ; b` run the next command after a success, after a failure, or always. Each operator is a word of its own, as `|` is.
- An argument with a space reaches the programs of `/bin` and `argv` of C programs as one word. **BREAKING** for other assembly programs that split `ARGPTR` themselves: a space inside a word is byte 1 there.
- Wildcards now also find names with a space, and names such as `<`.
- `"$@"` keeps the arguments apart and `"$*"` makes one word of them.
- A line that builds its program is not expanded a second time.
- Tab completion becomes a third part of the shell that is fetched when Tab is pressed.

Not planned: backslash, `if`, `$(...)`, groups, empty arguments (`''` alone is no word), and operators without spaces.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `os-shell`: quotes, lists, wildcards, scripts and the third part.
- `c-runtime`: `argv` with spaces in a word.

## Impact

`examples/bin/{sh,echo,vi,play}.asm`, `examples/bin/run.c`, `examples/src/cc/stages.c`, `examples/lib/bin/tool.asm`, `examples/lib/mcc/crt.asm`, `lib/six/args.c`, `include/os.asm`, tests, ADR 0156, `docs/os.md`, `docs/memory-map.md`, `docs/hardware.md` if it names the banks, the backlog and the slides.
