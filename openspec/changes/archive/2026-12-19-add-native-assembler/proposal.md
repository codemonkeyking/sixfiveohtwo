# Proposal

## Why

`mcc` and `cpp` now build inside the machine, but every `.asm` file is still assembled by the host's Go assembler when the shell runs it. A mini-C assembler closes the loop: C source to image with no host tool, the last step before the toolchain can stand alone.

## What Changes

- Add `asm`, a mini-C program in `examples/bin/asm.c` (with `examples/src/asm/`), run as `asm prog.asm`. It reads the source and writes the load image (ADR 0066) to `prog`, the path with `.asm` removed, through a temporary file and rename as `mcc` does.
- It accepts the syntax the host assembler accepts: all 6502 mnemonics and addressing modes, labels, `name = value`, `* =` and `.org`, `.byte`, `.text`, `<` `>` and `+offset` in values, `.macro`, and `.include` (relative, and root-absolute from `/`). Errors print as `file:line: message` and write nothing.
- `.overlay` and `GO` are refused with `unsupported: name` in this change; an image has no segments and no start request.
- The shell and `make` are unchanged. `/bin/name` is searched before `/bin/name.asm`, so `asm bin/cpp.asm` makes `cpp` run without the host assembler.
- Add an ADR and a spec, and update the status deck.

## Capabilities

### New Capabilities
- `native-assembler`: the in-machine `asm` command, its accepted syntax, output image, and errors.

### Modified Capabilities

None. The host assembler (`assembler` spec) keeps its behavior.

## Impact

- New: `examples/bin/asm.c`, `examples/src/asm/*.c`, a Godog feature, ADR 0096, `docs/adr/README.md`, `AGENTS.md` ADR list, deck slides (`glance`, `next`, `os` or `examples`).
- Needs `mcc`, `cpp` and `/lib/mcc` in the root, as in ADR 0086. No Go change except tests.
