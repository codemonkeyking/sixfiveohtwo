# Proposal

## Why

Step 2 of the port to Rust (ADR 0133). The assembler builds the ROM at every start, and text and display draw every screen, so the computer (step 4) cannot be ported before them. They need only the processor, which is done.

## What Changes

- Seven crates join the workspace: `assemble`, `load`, `text`, `video`, `clock` and `display`, each the Rust version of the Go package of that name with its tests, and `trace`, which the parity programs share. The window in `internal/display/window` stays for step 7.
- The parity check gets a second pair of programs. They assemble every `.asm` file in the repository, and thousands of damaged copies, and compare memory, origin, overlay segments and error texts. They also compare the text formats, the palette, the font, and every pixel of screenshots.
- A bug found on the way is fixed in both languages: a macro called with too few arguments crashed `go65`. It is now an assembly error.
- A change to an `.asm` file, or to one of these Go packages, runs the `rust` gate too.

`go65` stays the Go program. Out of scope: PNG files (step 6), the window (step 7), and the in-machine assembler, which is 6502 code.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `host-parity`: the assembler and the display join the processor.
- `assembler`: a macro called with too few arguments is an error.
- `pull-request-checks`: 6502 sources select the Rust check.

## Impact

- New: `crates/{assemble,load,text,video,clock,display,trace}`, `internal/parity/trace`, `internal/parity/hosttrace`.
- Changed: `internal/assemble` (the macro error), `internal/parity/cputrace` and its Rust twin (shared code moves out), `scripts/gates.sh`, `Makefile`, `AGENTS.md`, `README.md`, the deck.
- No new dependency. A new ADR, 0135, for the patterns without a regex crate and the errors of the file system.
