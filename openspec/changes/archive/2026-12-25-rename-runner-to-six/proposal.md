# Proposal

## Why

The runner is called `go65` after the language it was first written in. Go is gone ([ADR 0142](../../../docs/adr/0142-rust-is-the-only-host.md)), so the name is wrong, and it reads like the monitor's `G` (GO) command. The new name must not depend on the implementation language.

## What Changes

- **BREAKING** The command `go65` becomes `six`. Its flags, output and exit codes do not change, apart from the name in the usage text.
- **BREAKING** `GO65_CC65`, `GO65_CACHE`, `GO65_INCLUDE` and `GO65_NO_WINDOW` become `SIX_CC65`, `SIX_CACHE`, `SIX_INCLUDE` and `SIX_NO_WINDOW`.
- **BREAKING** The default cache of compiled C moves from `go65` to `six` in the user's cache directory. The old one is left in place, and can be deleted.
- **BREAKING** The cc65 target becomes `six`: `lib/six/`, `six.lib`, `six.cfg`, `six.h` and `sixsys.h`, installed in `tools/cc65/six`. The C functions `go65_*` become `six_*`. The names that never had the prefix (`k_*`, `mm_*`) stay.
- **BREAKING** The mini-C library files change in the same way: `six.h`, `six.def`, `six.asm`, `sixsys.h` and `sixsys.asm` in `/lib/mcc`.
- The crate `go65` becomes `six`, in `crates/six`, and the crates `go65-*` become `six-*`.
- There are no aliases: no old command, variable or header keeps working.
- README, docs, deck, NOTICE and AGENTS.md use the new name. Earlier ADRs, archived changes and the repository review keep the old one, as history.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

Only the name changes in each of these:

- `host`: the command, its usage text and its requirement titles
- `headless-run`: the command and `SIX_NO_WINDOW`
- `c-toolchain`: `SIX_CC65`, `SIX_CACHE`, the cache directory and the target's files
- `c-runtime`: `six.h` and `lib/six`
- `mini-c`, `mini-c-preprocessor`: `<six.h>`, `<sixsys.h>`, `six_stat` and `six_queue`
- `kernal-bitmap`, `interval-timer`, `wav-playback`: `include/six.h`
- `os-filesystem`: the command and `SIX_INCLUDE`
- `os-shell`, `native-run`, `standard-io`, `startup-screen`, `sound-device`, `text-window`, `firmware-rom`, `three-body-orbits`: the command
- `project-readme`: the command and the crate name
- `copyright-audit`: the name of the C runtime

## Impact

- About 180 files in `crates/`, `examples/`, `include/`, `lib/`, `features/`, `rom/` (one comment) and the docs, plus `Makefile` and `Cargo.lock`. No dependency, memory map or ROM byte changes.
- C programs outside this repo must change their `#include` and any `go65_*` call.
- `make clib` must run once, so that `tools/cc65/six` exists.
- Shell aliases and scripts that set `GO65_*` must be changed by hand.
