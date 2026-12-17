# Design

## Context

`dispatch` in `rom/monitor.asm` yields request 2 (`S`), 3 (`L`), 11 (`A`) or 12 (`RUN`) at `$93`. The host serves them with `serviceSave`, `serviceLoad` (`internal/monitor/monitor.go`) and `serviceAssemble`, `serviceRun`, `stepRun` (`internal/monitor/run.go`). The shell uses other requests (`ReqLoad`, `ReqExec`).

## Goals / Non-Goals

**Goals:** remove the four commands, ROM and host, and record the comparison and bytes freed.
**Non-Goals:** using the freed bytes; new shell commands to replace save; touching `D`, `:`, `G`, `R` or quit; `rom/monext.asm` (none of the four lives there).

## Decisions

- **Scope (operator's choice).** Woz-minimal: all four go. The survey does not force this: the Apple ][+ can load and save (`R`/`W`, cassette) and add-on C64 monitors have all three. The ADR says so.
- **Survey (checked).** Apple ][+ Autostart ROM: `W` writes and `R` reads cassette, `L` disassembles, no mini-assembler ([ROM listing](https://6502disassembly.com/a2-rom/AutoF8ROM.html), [reference manual](https://archive.org/stream/Apple_II_Reference_Manual_1979_Apple/Apple_II_Reference_Manual_1979_Apple_djvu.txt)). Woz Monitor: none of the three ([listing](https://www.sbprojects.net/projects/apple1/wozmon.php)). C64: Supermon64 has `a`, `l`, `s` ([README](https://github.com/jblang/supermon64)).
- **Delete `run.go`'s RUN machinery, keep what the shell shares.** `RunHooks`, `WithTryKey`, `WithTitle`, `pollKey`, `captureGo`, `applyGoStop` stay. `runState`, `stepRun`, `finishRun`, `serviceAssemble`, `serviceRun`, `assembleFile` go, with anything else the compiler or linter then reports unused.
- **Retire request codes 2, 3, 11, 12 and `$2D = $FF`.** Do not renumber the others. An unknown code already sets `ENOSYS`.
- **Keep shared-behavior coverage.** Several `run_test.go` and `runhooks_test.go` tests drive key waits, BRK frames, pacing and Ctrl+C through `RUN`. Port those the shell's program path does not already cover; delete only RUN-specific ones (palette restore, fresh line, `A`).
- **New ADR 0082** supersedes ADR 0062 and amends 0010 and 0066. Statuses change; text is not rewritten.

## Risks / Trade-offs

- A monitor-only session cannot load or save → documented; use `go65 -root` and `mon path`.
- Nothing can save memory to a file anymore (the shell has no save command) → accepted; a shell command would be a separate change.
- No named consumer for the freed bytes → ADR records them as headroom (65 → 328 bytes free), not as a gain already used.
