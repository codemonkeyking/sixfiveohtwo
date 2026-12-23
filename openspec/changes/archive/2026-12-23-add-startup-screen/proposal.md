# Proposal

## Why

`make run` opens a window on a bare text prompt, which shows nothing of what the machine can draw. The status deck opens with a neon TRON page; the machine should greet people the same way, drawn by its own 6502 code.

## What Changes

- A new program, `/bin/splash`, draws the deck's first page on the 320×200 hires page: a dark blue-black ground, a cyan perspective grid under an orange horizon, `sixfiveohtwo` in wide, square, glowing cyan letters, a short description, and a row of cyan tags with one orange one.
- `go65 -root dir` in a window shows it before the first prompt, if the root has the program. It ends at a key or after 5 seconds.
- A new flag, `-nosplash`, boots straight to the prompt.
- Headless sessions, the monitor without `-root`, and `.asm` file runs do not show it. `splash` can be typed at any prompt.
- The host assembles `/bin/splash.asm` in native build mode too, so the boot does not wait for the in-machine assembler.

## Capabilities

### New Capabilities

- `startup-screen`: what the startup screen shows, when it appears, how it ends, and what it leaves behind.

### Modified Capabilities

- `native-run`: `/bin/splash.asm` is built by the host in native mode.

## Impact

- New `examples/bin/splash.asm`; `cmd/go65` (flag and boot), `internal/monitor` (an option that types keys), `internal/osfs` (the build exception).
- ADR 0129, `README.md`, `docs/os.md`, and the deck slides `os`, `examples`, `glance` and `next`.
- No change to the ROM (102 bytes free), the shell (3 bytes free), the memory map or dependencies.
