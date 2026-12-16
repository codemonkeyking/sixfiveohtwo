# Repository review

Date: 2026-12-15. Change: `review-repository-gaps`. Each finding has a GitHub issue (table at the end); each fix lands with its own passing test instead of a skipped one. Findings are ranked most severe first. "Confirmed" means a test shows it (skipped test named in the finding). "Unverified" means read from the code only.

## Coverage of the review

| Area | Depth |
| --- | --- |
| `internal/cpu` and `opcode`, `math`, `control`, `branches`; `registers`, `flags` | Read in full (`flags` and most of `registers` only skimmed). Per-function coverage measured. `make functional` run. |
| `internal/computer` (`bank.go`, `mm.go`, `stdio.go`, `rtc.go`, `computer.go`) | Read in full. Other files (video routines, orbits model) not read. |
| `internal/osfs`, `internal/assemble` (include path), `internal/cc` (`cache.go`) | Read the filesystem, load, include and cache paths. The assembler's expression and macro code was not read. |
| `internal/monitor` | `osreq.go`, parts of `run.go` and `monitor.go`. `editor.go`, `pipeline.go`, `banks.go` not read. |
| `internal/keyboard`, `clock`, `tty`, `text` | Read. |
| `internal/display`, `video`, `load`, `cmd/go65` | Skimmed (`load` and `cmd/go65` call sites only). `display` and `window` not read. |
| `rom/kernal.asm` | Read: CHROUT, COUT, scroll and the move table, SETPAL/GETPAL, RND, WRAP, BCOPY, HPLOT, HLINE, WAIT, RDKEY, UMUL/SMUL/UDIV/SDIV. Not read: USQRT, HCHAR, LINE bodies. Move-table offsets and lengths checked by hand against the text layout. |
| `rom/shell.asm` | Read: line input, tokenize, word matching, the syscall stubs' table. Built-in command bodies not read; each was mapped to its feature and Go tests. |
| `rom/monitor.asm`, `rom/monext.asm` | Read the entry loop, `get_line` and the dispatch chain. Command bodies and the extension ROM not read; commands mapped to the 55 hex-monitor scenarios and the Go tests. |
| `examples/` | Every `.asm` file assembled (throwaway test, all pass). Checked the `.include` rule and the name-length rule. Program logic not reviewed. The `.c` files not read. |
| `features/`, `*_test.go` | Scenario and test names counted and mapped to commands. Assertions inside tests not reviewed. |
| Specs and ADRs | Spot-checked `brk`, `kernal-math`, `os-filesystem`, ADR 0045, 0054, 0074, 0078 and the ADR index (78 files, all in the index and in AGENTS.md). Not every spec compared. |

Commands run: `go test ./... -cover`, per-function cover profiles, `make functional`.

Not checked, and so open for a follow-up pass: the command bodies of the shell, monitor and monitor extension, USQRT/HCHAR/LINE in the kernal, `examples/bin/vi.asm` and the other example programs' logic, the assembler's expression and macro code, the display and window code, and the specs not listed above.

## Status (2026-12-16)

All sixteen findings have a GitHub issue (table at the end) and a merged PR. One part stays open: the C `#include` half of R-03 (issue #67).

| Finding | Outcome |
| --- | --- |
| R-01, R-02, R-09, R-11, R-12, R-13, R-14, R-15, R-16 | Fixed, each with its own test. |
| R-03 | Fixed for `.asm` includes (allowed: the root and the system include directory). **Not fixed for a C `#include`**, which cc65 reads unsandboxed: issue #67. |
| R-04 | `make functional` runs in CI and fails if its binary is missing. |
| R-05 | `internal/text`, `video` and `monitor` are in the 90% gate. `tty`, `window` and `rom` stay out (a pty, a GUI, and unreachable error branches). |
| R-06 | CPU edge-case tests added; the cpu packages are at 99.0%. The duplicate-opcode panic in `opcode.Register` is not reachable through `internal/cpu`. |
| R-07 | Resolved by an opt-in hardware BRK (ADR 0079); the default stays the monitor stop. |
| R-08 | Fixed (a key from the losing read is kept). |
| R-10 | A load below `$0800` is refused (`writes OS memory at $xxxx`). |

Not covered by this review, and closed without a second pass: see "Not checked" above.

## Findings

### R-01 (defect, confirmed): a runaway guest program panics the host
`internal/cpu/opcode/execute.go:112-143`. When `Limit` steps pass without a stop, `RunFromMemory` calls `panic("GO did not return ...")`. Nothing in the repo calls `recover`. `Limit` defaults to 1,048,576 steps. Callers that use it unchanged: `internal/load/load.go:27`, `internal/assemble/assemble.go:695` (the `GO` directive), `cmd/go65/main.go:318` (16,777,216 steps through `HostLimit`).
Failure: a file whose code is `JMP *` and is run with `go65 file.asm` crashes with a Go stack trace instead of stopping.
Fix: return `Result{Stop: "limit"}`, and have each caller print a message.
Test: `internal/cpu/review_test.go` `TestReviewR01RunawayProgramDoesNotPanic`.

### R-02 (defect, confirmed): a slice that ends exactly on the return runs the caller's code
`internal/cpu/opcode/execute.go:118-139`. The resume check is `steps > 0 && c.PC == resume`, and it runs at the top of the loop. If the slice limit ends a run right after the RTS that lands on `resume`, the run reports `slice`. The next `RunFromMemory` call starts with `steps == 0`, skips the check, and executes the code at `resume` as part of the program. `internal/monitor/run.go` avoids it by testing `c.PC == r.ctx.resume` after a `slice` stop. Any other caller of `Slice` has no such guard.
Fix: check `c.PC == resume` after executing, before the slice check, and return `rts`.
Test: `TestReviewR02SliceEndingAtResume` in `internal/cpu/review_test.go`.

### R-03 (spec mismatch, confirmed): `.include` reads files outside the mounted root
`internal/assemble/assemble.go:454-490`, `internal/osfs/osfs.go:461-473`. `osfs` documents that no path, `..` or symlink reaches outside the mount (header comment, `os.Root`). `assembleFile` then passes the host directory to `AssembleIn`, and `expandIncludes` calls `os.ReadFile` on `filepath.Join(dir, inc)` or on an absolute path. An `.asm` file in the root can include `../../x` or `/etc/...`. `compileFile` (`osfs.go:448-458`) also hands cc65 a host path, so a symlink inside the root can point a `#include` outside it.
Impact: the included text must assemble to matter, but the file is read and its content can be placed in memory or probed through error messages.
Fix: resolve includes through the `os.Root` (give `AssembleIn` a reader function), and reject absolute and `..` paths for mounted sources.
Test: `internal/osfs/review_test.go` `TestReviewR03IncludeCannotLeaveRoot`.

### R-04 (coverage gap): the strongest CPU test is not part of `make test` or CI
`internal/cpu/functional_test.go`, `Makefile:213-222`, `.github/workflows/pull-request-checks.yml`. Klaus Dormann's functional test skips when the binary is absent. The binary is not committed (GPLv3) and `make test` does not fetch it, so the 30.6M-instruction run passes only when someone runs `make functional`. It passed on this review (30,646,177 instructions). The CI jobs run `make test`, `make lint` and `make bdd` only.
Fix: add a CI step that runs `make functional`, or make `make test` fetch the file.

### R-05 (coverage gap): packages outside the 90% gate have low direct coverage
`Makefile:128-139` gates ten packages. Measured in their own packages: `internal/text` 27.3%, `internal/tty` 56.0%, `internal/display/window` 41.0%, `rom` 75.0%, `internal/monitor` 92.0%, `internal/video` 100%. `internal/text` has 0% on `ReadPalette`, `InitPalette`, `GlyphAddress`, `ColorAddress`, `WriteCell`, `paletteAddress`, `requireCol`. Other packages may reach them (not measured). `internal/tty` `makeRawFile` is 30.8% and `setTermios` 0%. The gate counts `internal/cpu` with `-coverpkg=./internal/cpu/...`; its own package reports 85.7%.
Fix: add `internal/text` and `internal/monitor` to the gate list, and give `internal/text` its own tests.

### R-06 (coverage gap): CPU edge cases with no direct test
From the cover profile (`-coverpkg=./internal/cpu/...`): `opcode.formatOperand` 36.8%, `FormatState` 66.7%, `inListingRange` 66.7%, `limit()` 66.7% (the `Limit > 0` branch), `OperandFromMemory` 71.4%, `signedOffset` 75% (the negative branch), `ROLByte`/`RORByte` 80% (carry-in branch), `Register` 75% (the duplicate-opcode panic), `cpu.Store` and `cpu.Load` 0%. Disassembly of most addressing modes is untested. Functional-test coverage hides these in `make functional` runs but not in `make test`.

### R-07 (spec mismatch, unverified): BRK does not push state or set I
`internal/cpu/control/control.go:5`. BRK's handler does nothing and advances PC by one. `openspec/specs/brk` and ADR 0009 describe it as a one-byte stop, so this is by design; it differs from silicon (push PC+2 and P, set I, jump through `$FFFE`) and `functional_test.go` re-implements the sequence in `hardwareBRK`. A program that relies on an IRQ/BRK handler cannot run. No fix needed unless interrupts become a goal; note it in the CPU docs.

### R-08 (defect, unverified): lost keys when stdin and a key source are both active
`internal/keyboard/keyboard.go:60-95`. `Fill` starts one goroutine on `d.src.Read()` and another on `d.Read()` per call. When one wins, the other keeps blocking. Its next key is read and sent to a buffered channel that nobody reads, so that key is dropped. It also leaks one goroutine per call.
Fix: keep one long-lived reader per source and a shared channel.

### R-09 (defect, unverified): an unknown syscall number reports success
`internal/monitor/osreq.go:200-263`. `serviceOS` has no `default` case. A request byte that is not handled stores `ERRNO = 0`, so the program sees success. The `h.fs == nil` case does return `ENOSYS`.
Fix: add a `default` that sets `osfs.ENOSYS`.

### R-10 (defect, unverified): loaded programs can overwrite OS state
`internal/osfs/osfs.go:489-502`, `computer.FirstFirmware`. Load guards `$D000-$FFFF` only. An image or `.asm` origin at zero page, the stack page, `$0400` (IOBUF), `$0500` (cwd) or the shell's variables overwrites OS state without a message. The shell is in ROM, but its zero-page request and argument bytes (`$93`, `$A0-$AF`) and its buffers live in RAM. This is likely intended (programs own RAM), but no spec says so.
Fix: state the rule in the `os-filesystem` spec, or reject loads that start below `$0800`.

### R-11 (defect, unverified): the cache serves an image older than a restored source
`internal/cc/cache.go:57-67`. Staleness is "source is newer than the image". A source restored with an older modification time (`git checkout`, `cp -p`, `touch -d`) is judged fresh and runs the old image. ADR 0078 accepts same-second misses; it does not mention restored times. Also, a `.dep` entry containing a space splits into two paths (`strings.Fields` in `parseDeps`), which are then unreadable and force a recompile every run; this is safe but slow.
Fix: store the source's size and mtime in the entry and compare for equality.

### R-12 (nit): stack and bulk writes skip the store hook
`opcode.Push`/`Pull` and `ExecuteBytes` (`execute.go:60-68`, `helpers.go:244-253`) write `c.Memory` directly, bypassing `MapLoad`, `MapStore` and `OnStore`. The memory-manager `Fetch` does the same (`internal/computer/mm.go:100-106`). ADR 0045 says stores notify the hook. For the stack that is harmless today (main RAM only). Document it in ADR 0045 or route the writes through `Store`.

### R-13 (nit): duplicated bank constants and a misleading error
`internal/computer/mm.go:111-114` hard-codes `0x0400` and `0x1700` where `internal/text` defines `TextBase`, `PaletteBase` and `PaletteBytes` (`bank.go` uses the constants). They match today; a change to the palette size would silently break video refresh after an MM command. `text.WriteString` returns "invalid text row" for text that runs past the last cell (`text.go:156`).

### R-14 (defect, confirmed): UDIV returns a wrong quotient with carry clear on overflow
`rom/kernal.asm:839-872`. UDIV runs 16 shift-subtract passes over a 32-bit numerator, so the high word `$06/$07` starts as the remainder. When that word is not below the divisor, the quotient needs more than 16 bits. The routine returns garbage and clears carry. `$00020000 / 2` gives quotient `$FFFF` and remainder `2` (not below the divisor). `openspec/specs/kernal-math` is silent on this and defines carry only for a zero divisor. SDIV inherits it. SDIV also returns the remainder with the sign of the divisor-magnitude rule (`-5 / 2` leaves remainder `+1`); the spec does not say which sign.
Fix: set carry when the high word is not below the divisor, and add the case and the remainder sign to the spec.
Test: `internal/computer/review_test.go` `TestReviewR14UdivQuotientOverflow`.

### R-15 (nit): the short-name rule is broken by `orbits.asm`
`examples/orbits.asm:101-169`. AGENTS.md requires `=` names of at least four characters in example and include files. `orbits.asm` defines 21 names of two or three characters (`SX`, `SY`, `BK`, `PK`, `R2`, `QN`, ...). `include/os.asm` keeps `FD`, which ADR 0074 records as an accepted exception. ADR 0074 itself covers only `kernal.asm` and `os.asm`, so AGENTS.md and the ADR disagree on scope.
Fix: rename the names, or narrow AGENTS.md to the include files.

### R-16 (nit): the deck's line counts are stale
`docs/deck/slides/glance.html:11` says shell 1082 lines; `rom/shell.asm` has 1138 (the `clear` command was added after). The 6.9k total still holds (1346 + 1155 + 1090 + 1138 + 2187 = 6916). AGENTS.md requires the numbers on `glance` to be true.

## Gap classes with no finding

- Address wrap in the CPU: `TestMemoryWrapOnStore` and the functional test exercise it; zero-page wrap (`ReadWordZeroPage`, `ZeroPageIndexed`) and `JMP (ind)` page wrap are implemented correctly on reading.
- Decimal mode: follows Clark's sequences; the functional test (decimal enabled) passes.
- Branch page-cross cycles: correct in `opcode.Branch`.
- Unchecked errors in the files read: none found other than the ones above.

## Test mapping notes

- Shell built-ins `cd`, `mkdir` and `rm` have feature scenarios but no Go test; `exit` has a Go test but no feature scenario.
- vi has 53 Go tests; the standard-I/O port has `stdio_test.go` and `osredir_test.go`; the hex monitor has 55 scenarios. No monitor command without any test was found by name.
- The ROM was read only in part (see the coverage table), so firmware defects are not ruled out.

## Issues

| Finding | Issue |
| --- | --- |
| R-01 | #33 |
| R-02 | #34 |
| R-03 | #35 |
| R-04 | #36 |
| R-05 | #37 |
| R-06 | #38 |
| R-07 | #39 |
| R-08 | #40 |
| R-09 | #41 |
| R-10 | #42 |
| R-11 | #43 |
| R-12 | #44 |
| R-13 | #45 |
| R-14 | #46 |
| R-15 | #47 |
| R-16 | #48 |
