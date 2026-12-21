# Design

## Context

Observed in the code today:

- **Syscalls exist** (ADR 0065): open, read, write, close, readdir, chdir, mkdir, getcwd, exec, screen, load, remove, rename, stat, queue. Each stub in `rom/shell.asm` stores a request code and yields to Go (`serviceOS`, `internal/monitor/osreq.go`).
- **Native already:** `mcc`, `cpp`, `asm`, `make`, `vi`, the shell prompt and `cd`/`ls`/`cat` (ADRs 0086, 0090, 0094–0096).
- **Still Go:** assembling and compiling on exec, pipelines, the bank command, load images, boot assembly of the ROM.

## Goals / Non-Goals

**Goals:** a ranked candidate list with a disposition and a reason for each.

**Non-Goals:** implementing any candidate; removing the host assembler, which is the reference `asm` is tested against (ADR 0096); changing CPU, memory-map or display devices.

## Candidates

Disposition: S = syscall, N = native 6502, K = keep on host. Value: H/M/L.

| # | Where (Go) | What it does | Disp. | Value |
|---|-----------|--------------|-------|-------|
| 1 | `osfs.assembleFile` (`osfs.go:496`), `AssembleOverlays` | Shell exec of `.asm` assembles on the host | N: exec runs `/bin/asm` (or a cached image) then loads the image; host path stays for tests and `-headless` | H |
| 2 | `osfs.compileFile`, `internal/cc` (cc65, cache) | Shell exec of `.c` shells out to cc65 | N: exec runs `cpp`, `mcc`, `asm` as a chain, using the image cache; cc65 only bootstraps | H |
| 3 | `monitor.parseLine`, `serviceLine`, `startStage`, `serviceStageDone` (`pipeline.go`) | Splits `\|`, `<`, `>` and keeps stages on the host | N for parsing (shell.asm); S stays for the open/close of redirected streams | H |
| 4 | `monitor.serviceQueue`, `nextQueued` (`queue.go`) | Holds the queue of lines `make` leaves for the shell | N: queue in OS memory or an aux bank; SYSQUEUE becomes a plain call | M |
| 5 | `monitor.bankLine`, `serviceBank` (`banks.go`) | Parses and prints `n/start.end` and bank deposits for the monitor | N in `rom/monext.asm`, with a read/write-bank call over the memory manager | M |
| 6 | `osfs.Exec` search of `/bin`, `/bin/x.asm`, `/bin/x.c` | Path lookup and extension dispatch | N: the shell tries `/bin/x`, then builds, using SYSSTAT | M |
| 7 | `osfs.putSegments`, `OverlaySlot`, `loadImage` | Places overlay segments in aux banks, loads images | S: one `SYSLOAD` form for images; overlay placement through the memory manager | M |
| 8 | `FirstFirmwareChange`, OS-memory write checks (`assembleFile`) | Refuses a program that writes firmware or `$0000`–`ProgramBase` | K: protection, not policy a program can do | L |
| 9 | `monitor.readKey`, `TranslateKeys`, `ANSIScreen` (`editor.go`) | ANSI key and screen translation for the terminal | K: host terminal adapter | L |
| 10 | `osfs.errString`, `Errno.Message`, `errText` (`pipeline.go`) | Error texts printed by the shell | N: table in ROM, indexed by errno | L |
| 11 | `cmd/go65` `parseArgs`, title, screenshot, cache dir | Launch flags and host window | K: launch only (AGENTS.md) | L |
| 12 | `internal/osfs` `FS` read/write/readdir/stat/rename/remove/mkdir/chdir | The host directory itself | K: the only thing the machine cannot do | — |
| 13 | `internal/computer` `mm.go`, `stdio.go`, `rtc.go`, `bank.go` | Memory manager, stdio, clock, bank mapping | K: devices | — |
| 14 | `rom/firmware.go` boot assembly of kernal, monitor, shell, monext | Host assembles ROM text at start | N: ship prebuilt images (`go:embed` of assembled bytes built by `asm`); keeps Go off the boot path | M |

## Decisions

- Order by dependency: 1 and 2 together first, since exec is the one place a program cannot build another program natively; then 3 and 4 (shell); then 5–7; 14 last.
- Keep the host assembler and cc65 as the bootstrap and reference. A candidate "moves" only when the native path is tested byte for byte against it.
- Candidate 1 keeps the host assembler as a fast path for `-headless` and tests; the shell's exec uses the native path (decided by the user).
- Each accepted candidate is its own OpenSpec change with an ADR where it changes the syscall table or memory use.

## Pull requests

Accepted: rows 1–7, 10 and 14, plus the device candidates D1–D6 below; rows 8, 9, 11, 12, 13 stay on the host. One PR (and one OpenSpec change) each, in this order:

| PR | Rows | Change |
|----|------|--------|
| 1 | D1 | File device: a register-level file port at the I/O page, so programs and the monitor use files without the shell's syscall stubs |
| 2 | 1, 2, 6 | Shell exec builds `.asm` and `.c` natively and looks up `/bin` itself; host fast path stays for `-headless` and tests |
| 3 | 3 | Pipeline parsing in `shell.asm` |
| 4 | 4 | Shell queue in 6502 |
| 5 | 5 | Bank command in `monext.asm` |
| 6 | 7 | Overlay placement and image load through the file device and memory manager |
| 7 | 10 | Error-text table in ROM |
| 8 | D2 | More `/dev` entries: `null`, `zero`, `tty`, `rtc`, `random` (backed by `RND`) |
| 9 | D3 | Timer and IRQ source, building on opt-in hardware BRK (ADR 0079) |
| 10 | D4 | Sound or tone device |
| 11 | D5 | Joystick and mouse port |
| 12 | D6 | Serial or network port (low priority; may be deferred) |
| 13 | 14 | Prebuilt ROM images embedded in place of boot assembly |

Rows 1, 2 and 6 share one PR because they are the same exec code. PR 1 comes first because PRs 2 and 6 build on the file device; it may change the syscall table, so it needs an ADR. PR 13 is last: it needs `asm` to build the ROM, and it freezes the ROM layout the other PRs change. The device PRs 8–12 are independent of each other and may be reordered or dropped; each needs an I/O page address and an ADR.

Device candidates: D1 file device, D2 `/dev` entries, D3 timer/IRQ, D4 sound, D5 joystick/mouse, D6 serial/network. The sprite engine and double hi-res are kernal and memory-layout features, not devices (backlog 1–3).

## Risks / Trade-offs

- Native build on exec is slow in simulator cycles (ADR 0096); it needs the image cache first or a visible wait.
- OS memory (`$1800`–`$1FFF`) and ROM space ($DA00–$EFFF) are tight; 3 and 5 may not fit without moving code to `/bin`.
- Moving pipeline state off the host (3) loses the protection that stages cannot overwrite each other (ADR 0068); it needs an aux bank.
