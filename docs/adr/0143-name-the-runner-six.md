# 143. The runner is named `six`

Date: 2026-12-25

## Status

Accepted. Changes the names in ADR 0044, 0071, 0078, 0123 and 0142, and in every other record that says `go65`.

## Context

The runner was `go65` because Go was its language. ADR 0142 removed Go, and the name also reads like the monitor's `G` (GO) command. A new name should outlast the language of the host.

## Decision

- **The runner is `six`**, short to type and from the project's name. Rejected: `rust65`, which repeats the mistake; `sim65`, which is the simulator that cc65 ships; `sixfive` and `sixfiveohtwo`, which are longer to type.
- **Everything has the new name:**

  | Old | New |
  | --- | --- |
  | `go65`, `crates/go65`, `go65-*` | `six`, `crates/six`, `six-*` |
  | `GO65_CC65`, `GO65_CACHE`, `GO65_INCLUDE`, `GO65_NO_WINDOW` | `SIX_CC65`, `SIX_CACHE`, `SIX_INCLUDE`, `SIX_NO_WINDOW` |
  | `go65` in the user's cache directory | `six` |
  | `lib/go65`, `go65.lib`, `go65.cfg`, `go65.h`, `go65sys.h` | `lib/six`, `six.lib`, `six.cfg`, `six.h`, `sixsys.h` |
  | `go65.def`, `go65.asm`, `go65sys.asm` in `/lib/mcc` | `six.def`, `six.asm`, `sixsys.asm` |
  | `go65_*` in C | `six_*` |

- **There are no aliases.** Rejected: headers with the old names that include the new ones, because they would keep `go65` in the C API.
- **Names without the old prefix stay**: `k_*`, `mm_*`, and the project, `sixfiveohtwo`.
- **History is not rewritten.** Where an earlier ADR, an archived change or the repository review says `go65`, read `six`.
- **The CI build caches get a new prefix.** Coverage also counts the builds of crates that are gone, as lines that no test reaches, so a cache with `go65` in it fails the gate.

## Consequences

- C programs outside the repo have to change their `#include` and their `go65_*` calls.
- An old `GO65_*` variable is ignored without a message.
- The old cache of compiled C stays until it is deleted.
- In a checkout from before this change, `make clib` has to run once, and `target/llvm-cov-target` has to be deleted before `make test`.
