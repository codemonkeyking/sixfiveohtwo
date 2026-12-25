# Design

## Context

See proposal.md for the reason. The name has five forms: the bare word, `go65-` (packages), `go65_` (Rust paths and C functions), `GO65` (variables, include guards and one make variable), and `go65sys`. No tracked file outside history uses `six` as a command, crate, file or identifier; `six:` is only a label in a test program in `features/asm.feature`.

## Goals / Non-Goals

**Goals:** one name everywhere; a diff that can be reviewed as a rename; file history that `git log --follow` can trace.

**Non-Goals:** changing behavior, flags, or the project name `sixfiveohtwo` (the window title stays); renaming `k_*` and `mm_*`; publishing crates.

## Decisions

- **The name is `six`.** It is short and comes from the project's name. Rejected: `sim65`, which cc65 already ships as its simulator; `sixfive` and `sixfiveohtwo`, which are longer to type.
- **No aliases.** The repo holds every known user of the names. Rejected: forwarding headers `go65.h` and `go65sys.h`, which would keep the old name in the C API.
- **A plain substitution**, `go65` to `six` and `GO65` to `SIX`, since every form maps the same way. It covers tracked files except `docs/adr/`, `openspec/`, `docs/backlog.md` and `docs/review/repository-review.md`. `git mv` moves the files and directories first.
- **Write `six` as code in prose**, so it does not read as the number: "the `six` target". The substitution cannot do that, so prose is read afterwards.
- **One commit for code, C target and build.** The crates, headers and Makefile name each other, so a part of the rename does not build.
- **Main specs change at archive**, from the deltas. Deltas cannot carry two things: the Purpose of `host`, `headless-run` and `c-runtime`, and two scenario titles (the validator reads a new title as a dropped scenario). A task edits those directly, with the titles changed in the deltas too.
- **ADR 0143 records the name.** Earlier ADRs are not rewritten; 0143 says that `go65` in them means `six`.

## Risks / Trade-offs

- [`six` sorts differently from `go65`, so `use` lines, Cargo dependency lists and directory listings change order] → run `cargo fmt`, sort the dependency lists, and let the tests of `ls` and `/lib/mcc` show any other change.
- [A stale `tools/cc65/go65` hides a reference that was missed] → delete that directory before the integration run.
- [A user's `GO65_*` variable is ignored without a message] → README and ADR 0143 list the old and new names.
- [`six` is hard to search for] → `crates/six`, `six-` and `SIX_` are distinct.
- [Program sizes change slightly with the shorter names in the compiler tools] → the size and cycle tests show it; correct a pinned number only when the name explains it.

## Migration Plan

Run `make clib`, change shell aliases and `GO65_*` variables, and delete `go65` in the user's cache directory if wanted. To roll back, revert the commit and run `make clib`.
