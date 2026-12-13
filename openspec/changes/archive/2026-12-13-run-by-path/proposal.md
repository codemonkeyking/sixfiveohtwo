# Proposal

## Why

The OS shell only runs programs from `/bin`. To run `examples/hello.asm` or a binary you just wrote, you must first copy it into `/bin`. Linux shells run any file you name by path (`./prog`, `/games/life`), and the shell should too.

## What Changes

- A command word that contains `/` is a path to the program, resolved from the current directory like any shell path. `/bin` is not searched for it.
- A path ending in `.asm` is assembled at its origin, as `/bin/<name>.asm` is. `.include` lines resolve from that file's own host directory.
- Any other path is a binary whose first two bytes are its load address, as `/bin/<name>` is.
- Arguments, the call through `ARGPTR`, the firmware refusal, and the window title work as they do for `/bin` programs.
- A missing path prints `<path>: No such file or directory`, not `command not found`. A directory prints `<path>: Is a directory`.
- Programs that draw in frames with BRK, like `examples/life.asm`, run from the shell as they do under `RUN`: each BRK shows the page and latches a pending key. Ctrl+C or an unknown opcode returns to the shell prompt instead of ending the session. Before this, `./life.asm` ended the session at its first BRK.
- A bare word with no `/` still looks only in `/bin`. Assumption: `hello.asm` in the current directory runs as `./hello.asm`, as on Linux.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `os-shell`: commands can be given as a path to a `.asm` or binary file.
- `hex-monitor`: `S` and `L` use load images with a 2-byte load address.

## Impact

- `internal/osfs`: `Exec` accepts a path when the name contains `/`.
- `rom/shell.asm`: a missing path prints the host's message instead of `command not found`; a new entry at `$DA21` prints why a program was stopped and prompts; the prompt clears a latched key.
- `internal/monitor`: the pump runs shell programs in BRK frames and stops them back to the shell.
- Tests in `internal/osfs`, `internal/monitor` (shell), and `features/os-shell.feature`. Docs: `docs/os.md`, README.
- `make run` now boots the OS shell on `examples/` (it was `make os`); the monitor is reached with the shell's `mon`, and `make mon` is not a target.
- The monitor's `X` or `Q` returns to the shell when it was entered with `mon`; the shell's `exit` still ends the session.
- `mon path` loads a `.asm` or binary file into memory, prints its load address, and enters the monitor without running it.
- **BREAKING** The monitor's `S` writes the same binary format (a 2-byte load address, then the bytes). `L path` loads at that address and prints it; `L addr path` loads elsewhere. Raw images without the address no longer load.
- Builds on the lightweight OS (PR #15).
