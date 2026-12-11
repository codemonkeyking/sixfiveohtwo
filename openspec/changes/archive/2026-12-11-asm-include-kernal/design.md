# Design

## Context

See proposal.md — Why. `assemble.Source` takes a string and has no include directory. `load.File` reads a path then calls `Source`. `go65` already loads multiple argv files independently; that is not shared symbols. `=` names matching `^[A-Za-z]{3}$` are rejected as mnemonics. Next ADR is 0049. Firmware remains `rom/kernal.asm`.

## Goals / Non-Goals

**Goals:**

- Expand `.include "path"` before macros/encode, resolving relative to the including file.
- Ship `include/kernal.asm` (comments + `=` only) for jump table and kernal ZP.
- Point examples at that file; keep program-local constants in the examples.
- Record ADR 0049; mention it from AGENTS.md and README.

**Non-Goals:**

- Linking multiple object files or a search path (`-I`).
- Changing `go65` argv multi-load semantics.
- Rewriting `rom/kernal.asm` / `rom/monitor.asm` to include the user file.
- Allowing 3-letter `=` names.

## Decisions

1. **`.include` in the assembler, not a second argv load.** Argv files do not share labels. Include inlines source into one assemble. Alternative: concatenate files in `load` — weaker (no relative nested includes, no per-file origin of the include line).

2. **Quoted path relative to the including file.** `.include "../include/kernal.asm"` from `examples/`. Absolute paths allowed. Unquoted tokens are out of scope.

3. **Track include stack by resolved real path.** Cycle = path already on the stack. Missing file: error contains the path; do not write memory (same as other assemble failures).

4. **`load.File` / `AssembleFile` pass the file directory.** Existing `Source(cpu, text)` stays for tests; `.include` in a string-only assemble fails unless we treat cwd as the base. Prefer: string assemble with `.include` errors “include requires a file path” OR resolves from `os.Getwd()`. Choose: resolve relative includes from the source file dir when assembling a file; when assembling a string, relative includes fail with a message that names that. Tests for include write temp dirs and assemble by path.

5. **`include/kernal.asm` vs `rom/kernal.asm`.** User include is documentation + EQU. Firmware stays the JMP bodies. Names: `KCLS`, `KCHROUT`, `KSCROLL`, `KRSCROLL`, `KPLOT`, `KSETCOL`, `KGETCOL`, `KSETPAL`, `KGETPAL`, `KRND`, `KRDKEY` (avoid 3-letter CLS/INK). ZP: `CURCOL` `$24`, `CURROW` `$25`, `PACKCOL` `$26`, `KEYLAT` `$27`, `PALPTR` `$0A` (lo; document hi `$0B`), `RNDSEED` `$0C` (document `$0D`). Jump table: CHROUT `$FFD2`, RSCROLL `$FFD5`, SETCOL `$FFD8`, GETCOL `$FFDB`, SETPAL `$FFDE`, GETPAL `$FFE1`, RND `$FFE4`, CHROUT `$FDED`, CLS `$FFE7`, SCROLL `$FFEA`, PLOT `$FFED`, RDKEY `$FD0C`.

6. **ADR 0049** applies to `examples/` and `include/`. Firmware comments stay as they are. AGENTS.md one bullet pointing at 0049.

## Risks / Trade-offs

- [Examples hard-code `../include/kernal.asm`] → Mitigation: document that relative path; no `-I` in this change.
- [String-only `Source` + `.include`] → Mitigation: fail clearly; tests use file assemble.
- [Duplicate `=` after include] → Mitigation: existing label/`=` duplicate errors apply.

## Migration Plan

Add assembler + tests; add `include/kernal.asm`; convert `examples/*.asm`; ADR 0049 + index; README/AGENTS. Rollback: drop include directive and revert examples to local EQU.

## Open Questions

None.
