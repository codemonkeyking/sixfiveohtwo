# AGENTS.md

Guardrails for working on sixfiveohtwo, a 6502 simulator. `cmd/go65` creates the computer and launches the resident monitor at `$F000`. `rom/monitor.asm` is the hex monitor in upper memory. `internal/monitor` is the host adapter. `internal/cpu` is the public processor. `internal/computer` is the machine. Opcode handlers live in `internal/cpu/{registers,flags,branches,math,control}`. Read `docs/adr/README.md` before changing the runtime, module system, test stack, memory model, or public CPU API.

## Go

- Stay on the toolchain in `mise.toml`: Go 1.27.5 and golangci-lint. Run commands with `mise exec` when the shell is not already activated.
- Keep stdin and stdout in `cmd/go65` only as launch: parse its flags (`go65 -h` lists them) and optional `.asm` paths, create the computer, GO loaded files and exit, boot the OS shell when `-root` is given, or start the monitor when no files are given. Command parsing lives in `rom/monitor.asm`. `internal/monitor` feeds keys, files, GO, and the session pump. Processor behavior stays in functions that tests can call without starting the session.
- Memory is a 64KiB `[65536]byte`. Addresses are 16-bit and wrap.
- Return an error with the offending value in the message. Leave the processor unchanged when a byte sequence cannot be executed.
- Prefer the Go standard library. Add a module dependency only when it cannot do the job, and record that choice in an ADR.
- Match the style already in the file you are editing. Name exports. Keep packages focused enough to test without a harness.
- Commit subjects are a capitalized imperative sentence (why, not a Conventional Commits prefix), optional trailing period, at most 120 characters.
- Example and include `.asm` files follow [ADR 0049](docs/adr/0049-documented-asm-includes.md): comments, `.include` of `include/kernal.asm`, and `=` names for immediates and addresses, of any length but not the name of an instruction ([ADR 0124](docs/adr/0124-names-of-any-length.md)). The mini-C library in `examples/lib/mcc/` defines its own kernal names instead ([ADR 0086](docs/adr/0086-mini-c-compiler.md)).

## Rust

The host is being ported to Rust, one layer at a time, beside the Go version ([ADR 0133](docs/adr/0133-port-the-host-to-rust.md)). `go65` stays the Go program until the last step. `docs/backlog.md` lists the steps that are left.

- Stay on the toolchain in `mise.toml`: Rust 1.100.1 and `cargo-llvm-cov`. Crates are in `crates/`, one for each ported Go package and with its name: `assemble`, `cc`, `clock`, `computer`, `cpu`, `display`, `go65` (`cmd/go65`), `keyboard`, `load`, `monitor`, `movie`, `osfs`, `rom`, `sound`, `soundtest`, `speaker` (`internal/sound/speaker`), `testroot`, `text`, `tty`, `video` and `window` (`internal/display/window`) ([ADR 0134](docs/adr/0134-rust-processor-core-and-bus.md), [ADR 0135](docs/adr/0135-rust-assembler-and-display.md), [ADR 0136](docs/adr/0136-rust-sound-and-nanomp3.md), [ADR 0137](docs/adr/0137-rust-computer-and-devices.md), [ADR 0138](docs/adr/0138-rust-files-session-and-c.md), [ADR 0139](docs/adr/0139-rust-headless-program.md), [ADR 0140](docs/adr/0140-rust-window-and-speaker.md)). `crates/examples` has the tests of the C examples, which run optimized and count for no coverage, and so does `crates/features`, which runs `features/` and the c-testsuite ([ADR 0141](docs/adr/0141-rust-feature-runner.md)).
- **A ported package changes in both languages in the same commit**, tests included. A new kind of case goes into both programs of a parity pair: `cputrace` for the processor, `hosttrace` for the assembler and the screen, `soundtrace` for sound, `machinetrace` for the computer, its devices and the ROM, `sessiontrace` for files, sessions and C programs, `featuretrace` for how feature files are read. A new step goes into `features/godog_test.go` and `crates/features/src/steps.rs`. `internal/parity/runs` starts both programs and compares whole runs; a new option goes there. A new directive also goes into `internal/parity/hosttrace/sources.txt`.
- `make rust` checks format, clippy, tests with 90% of lines covered, the features, and parity with Go. `make parity` compares the two alone, and `make rust-functional` fetches and requires the functional test, `make rust-c-testsuite` the c-testsuite.
- No `unsafe`, and no dependency that the ADRs do not name.

## SOLID

Apply these to the simulator, not as layers for their own sake.

- **Single responsibility.** Decode and execute live in `internal/cpu` / `internal/cpu/opcode`. Instruction families live in `internal/cpu/{registers,flags,branches,math,control}`. Monitor commands live in `rom/monitor.asm`. The host adapter lives in `internal/monitor`. `cmd/go65` only creates the computer and launches the monitor.
- **Open/closed.** Add an opcode by registering a handler in the matching family package `init`. Keep `ExecuteBytes` as the stable entry point.

  ```go
  opcode.Register(0xa9, opcode.Row{Bytes: 2, Cycles: 2, Execute: func(c *opcode.CPU, operand uint16) {
  	opcode.LoadAccumulator(c, byte(operand))
  }, Missing: "incomplete LDA #oper (A9 needs an operand byte)", Mnemonic: "LDA", Mode: "imm"})
  ```

- **Liskov substitution.** Anything that stands in for the processor accepts the same `cpu.New` state and `ExecuteBytes(cpu, bytes)` contract, including flags and program-counter wrap.
- **Interface segregation.** Export the operations callers use (`New`, `ExecuteBytes`, `CallFromMemory`, `RunFromMemory`, `ParseHexBytes`, `FormatState`, `Disassemble`). Keep decode tables and flag updates internal.
- **Dependency inversion.** The launch entry and host adapter depend on the processor functions. The processor does not import the monitor, assembler, stdin, or the test runner. `internal/computer` loads kernal ROM, the monitor image, and the default `$1300` palette onto a `cpu.New` machine.

## Tests

Add functionality test-first (TDD). For each behavior, write the failing test before the code that makes it pass: run it and see it fail for the expected reason, write the smallest change that passes, then refactor with the tests green. The same order applies to Godog scenarios in `features/` and to bug fixes, which start with a test that reproduces the bug. In an OpenSpec change, order each task's test before its implementation.

Unit tests pin branches and edge cases. Keep tests next to packages as `*_test.go`. Import `internal/cpu`, not opcode family packages. Call processor functions directly. Do not spawn the session. Cover flags, memory writes, wraparound, and inputs that must leave the processor unchanged.

The pre-commit hook runs only the gates the staged files can affect ([ADR 0080](docs/adr/0080-path-aware-local-gates.md)); `GATES=all git commit` runs every gate, and CI runs only the jobs the changed files can affect ([ADR 0081](docs/adr/0081-path-aware-ci.md)).

Run `make test` (90% statements on `internal/cpu`, `internal/computer`, `internal/assemble`, `internal/load`, `internal/display`, `internal/clock`, `internal/movie`, `internal/keyboard`, `internal/osfs`, `internal/cc`, `internal/text`, `internal/video`, `internal/monitor`, `cmd/go65`), `make lint`, `make bdd` (Godog on `features/`), and `make rust` when Rust or a ported Go package changes. `make help` lists targets. Examples run as `go run ./cmd/go65 examples/hello.asm` or `examples/ttt.asm` (or `make hello` / `make ttt`). `make run` boots the OS shell with `examples/` mounted as `/`; its `mon` command enters the hex monitor.

```go
func TestLDAZeroSetsZ(t *testing.T) {
	c := cpu.New()
	if err := cpu.ExecuteBytes(c, []byte{0xa9, 0x00}); err != nil {
		t.Fatal(err)
	}
	if c.A != 0 || !c.Z || c.N {
		t.Fatalf("A=%02X Z=%v N=%v", c.A, c.Z, c.N)
	}
}
```

## Merging and the admin override

The `main` ruleset on GitHub requires a pull request with passing checks. Repository admins can override it to merge a pull request. That override is for the human. **An agent must never use it without checking with the human first**, for that pull request, each time.

- This covers `gh pr merge --admin`, the same merge through the API or the website, and any change to the ruleset or its bypass list.
- A failing, missing or slow check is not a reason to override. Report it and ask.
- Approval to commit, push, open a pull request, or merge one in the normal way is not approval to override.

## Architecture decision records

Every architectural decision is an ADR in `docs/adr/`. The index is `docs/adr/README.md`. That index is the full list; update it in the same change as the record.

Write a new ADR when you change the runtime, module system, test stack, persistence, memory model, or the public CPU API. Also write one when a choice is hard to reverse or when a later reader would otherwise wonder why the code looks this way.

Use the next number and this shape:

```markdown
# N. Title

Date: YYYY-MM-DD

## Status

Accepted

## Context

## Decision

## Consequences
```

Status is `Proposed`, `Accepted`, `Superseded by ADR NNNN`, or `Deprecated`. Supersede a decision by adding a new ADR and changing the old status. Do not delete or rewrite history.

Current records: [0001](docs/adr/0001-pin-the-toolchain-with-mise.md), [0002](docs/adr/0002-use-es-modules.md), [0003](docs/adr/0003-separate-the-processor-from-the-repl.md), [0004](docs/adr/0004-node-test-and-cucumber.md), [0005](docs/adr/0005-track-instruction-cycles.md), [0006](docs/adr/0006-require-pull-request-checks.md), [0007](docs/adr/0007-husky-and-coverage.md), [0008](docs/adr/0008-javascript-hex-monitor.md), [0009](docs/adr/0009-stack-rts-brk-and-go.md), [0010](docs/adr/0010-host-file-memory-images.md), [0011](docs/adr/0011-carry-and-relative-branches.md), [0012](docs/adr/0012-overflow-flag-branches-and-nop.md), [0013](docs/adr/0013-absolute-addressing-and-binary-adc-sbc.md), [0014](docs/adr/0014-split-cpu-instruction-modules.md), [0015](docs/adr/0015-commitlint-commit-messages.md), [0016](docs/adr/0016-index-register-load-store.md), [0017](docs/adr/0017-indexed-load-store.md), [0018](docs/adr/0018-arithmetic-and-binary.md), [0019](docs/adr/0019-clear-set-and-transfers.md), [0020](docs/adr/0020-jmp-jsr-stack-rti.md), [0021](docs/adr/0021-character-memory.md), [0022](docs/adr/0022-foreground-background-nibbles.md), [0023](docs/adr/0023-split-glyph-and-color-planes.md), [0024](docs/adr/0024-rgba-palette-table.md), [0025](docs/adr/0025-host-assembler-and-kernal.md), [0026](docs/adr/0026-call-from-memory.md), [0027](docs/adr/0027-computer-loads-kernal.md), [0028](docs/adr/0028-computer-default-palette.md), [0029](docs/adr/0029-kernal-scroll.md), [0030](docs/adr/0030-kernal-cls.md), [0031](docs/adr/0031-kernal-plot.md), [0032](docs/adr/0032-kernal-rscroll.md), [0033](docs/adr/0033-resident-hex-monitor.md), [0034](docs/adr/0034-firmware-owned-monitor-session.md), [0035](docs/adr/0035-break-from-go.md), [0036](docs/adr/0036-monitor-disassemble.md), [0037](docs/adr/0037-monitor-assemble.md), [0038](docs/adr/0038-kernal-color-and-palette.md), [0039](docs/adr/0039-kernal-rnd.md), [0040](docs/adr/0040-pin-go-with-mise.md), [0041](docs/adr/0041-assembler-go.md), [0042](docs/adr/0042-go-only-host.md), [0043](docs/adr/0043-godog-features.md), [0044](docs/adr/0044-go65-argv.md), [0045](docs/adr/0045-cpu-store-hook.md), [0046](docs/adr/0046-golangci-lint-go127.md), [0047](docs/adr/0047-fyne-text-window.md), [0048](docs/adr/0048-masswerk-nmos-cycles.md), [0049](docs/adr/0049-documented-asm-includes.md), [0050](docs/adr/0050-kernal-word-wrap.md), [0051](docs/adr/0051-banked-8bpp-bitmap.md), [0052](docs/adr/0052-kernal-hline.md), [0053](docs/adr/0053-kernal-umul-smul.md), [0054](docs/adr/0054-kernal-div-sqrt-foval.md), [0055](docs/adr/0055-headless-linux-ci.md), [0056](docs/adr/0056-per-job-ci-caches.md), [0057](docs/adr/0057-nmos-decimal-mode.md), [0058](docs/adr/0058-project-openspec-skills.md), [0059](docs/adr/0059-resident-vi-editor.md), [0060](docs/adr/0060-vi-paging-and-replace-mode.md), [0061](docs/adr/0061-cout-return-and-backspace.md), [0062](docs/adr/0062-monitor-assemble-and-run-files.md), [0063](docs/adr/0063-monitor-extension-rom.md), [0064](docs/adr/0064-rom-above-d000.md), [0065](docs/adr/0065-lightweight-os.md), [0066](docs/adr/0066-load-images.md), [0067](docs/adr/0067-aux-video-banks.md), [0068](docs/adr/0068-standard-io-redirection-and-pipes.md), [0069](docs/adr/0069-bitmap-copy.md), [0070](docs/adr/0070-bitmap-alpha-blend.md), [0071](docs/adr/0071-cc65-c-programs.md), [0072](docs/adr/0072-kernal-wait.md), [0073](docs/adr/0073-hires-font.md), [0074](docs/adr/0074-kernal-names-four-characters.md), [0075](docs/adr/0075-real-time-clock.md), [0076](docs/adr/0076-kernal-line.md), [0077](docs/adr/0077-dev-standard-streams.md), [0078](docs/adr/0078-cache-compiled-c.md), [0079](docs/adr/0079-opt-in-hardware-brk.md), [0080](docs/adr/0080-path-aware-local-gates.md), [0081](docs/adr/0081-path-aware-ci.md), [0082](docs/adr/0082-minimal-monitor-without-file-commands.md), [0083](docs/adr/0083-confine-c-includes.md), [0084](docs/adr/0084-headless-mode-and-screenshots.md), [0085](docs/adr/0085-rename-syscall.md), [0086](docs/adr/0086-mini-c-compiler.md), [0087](docs/adr/0087-mini-c-operators-and-if.md), [0088](docs/adr/0088-mini-c-loops-switch-and-pointers.md), [0089](docs/adr/0089-mini-c-types-and-data.md), [0090](docs/adr/0090-mini-c-self-hosting-groundwork.md), [0091](docs/adr/0091-mini-c-overlays.md), [0092](docs/adr/0092-c-testsuite.md), [0093](docs/adr/0093-mini-c-preprocessor.md), [0094](docs/adr/0094-compile-cpp-with-mcc.md), [0095](docs/adr/0095-make-and-the-shell-queue.md), [0096](docs/adr/0096-native-assembler.md), [0097](docs/adr/0097-system-includes-under-slash-include.md), [0098](docs/adr/0098-clear-restores-the-text-palette.md), [0099](docs/adr/0099-file-device.md), [0100](docs/adr/0100-native-exec-build.md), [0101](docs/adr/0101-shell-parses-pipelines.md), [0102](docs/adr/0102-faster-local-gates.md), [0103](docs/adr/0103-hardware-design.md), [0104](docs/adr/0104-hardware-design-follows-the-memory-map.md), [0105](docs/adr/0105-io-page-low-and-rom-from-d000.md), [0106](docs/adr/0106-shell-queue-in-bank-1.md), [0107](docs/adr/0107-bank-lines-in-6502.md), [0108](docs/adr/0108-image-loader-in-6502.md), [0109](docs/adr/0109-shared-rom-routines.md), [0110](docs/adr/0110-shell-in-bin.md), [0111](docs/adr/0111-more-dev-entries.md), [0112](docs/adr/0112-tty-reads-the-keyboard.md), [0113](docs/adr/0113-interval-timer-and-irq.md), [0114](docs/adr/0114-sound-device.md), [0115](docs/adr/0115-second-sound-voice.md), [0116](docs/adr/0116-block-copy-and-print.md), [0117](docs/adr/0117-record-video-with-ffmpeg.md), [0118](docs/adr/0118-hires-shapes.md), [0119](docs/adr/0119-packed-sprites.md), [0120](docs/adr/0120-turned-sprites.md), [0121](docs/adr/0121-c64-like-sound.md), [0122](docs/adr/0122-play-wav-files.md), [0123](docs/adr/0123-mcc-kernal-bindings.md), [0124](docs/adr/0124-names-of-any-length.md), [0125](docs/adr/0125-mini-c-builds-everything.md), [0126](docs/adr/0126-play-mp3-files.md), [0127](docs/adr/0127-ls-in-columns.md), [0128](docs/adr/0128-shell-wildcards.md), [0129](docs/adr/0129-startup-screen.md), [0130](docs/adr/0130-segments-in-the-image-file.md), [0131](docs/adr/0131-page-some-functions.md), [0132](docs/adr/0132-xmas-loads-its-scene.md), [0133](docs/adr/0133-port-the-host-to-rust.md), [0134](docs/adr/0134-rust-processor-core-and-bus.md), [0135](docs/adr/0135-rust-assembler-and-display.md), [0136](docs/adr/0136-rust-sound-and-nanomp3.md), [0137](docs/adr/0137-rust-computer-and-devices.md), [0138](docs/adr/0138-rust-files-session-and-c.md), [0139](docs/adr/0139-rust-headless-program.md), [0140](docs/adr/0140-rust-window-and-speaker.md), [0141](docs/adr/0141-rust-feature-runner.md).

## Hardware design

`docs/hardware.md` is the paper hardware design for the memory map ([ADR 0103](docs/adr/0103-hardware-design.md), [ADR 0104](docs/adr/0104-hardware-design-follows-the-memory-map.md)). Whenever you change or propose a change to the memory map (ROM, RAM, I/O-page, or bank ranges, I/O registers or devices, `docs/memory-map.md`), update `docs/hardware.md` and the hardware slides in the same change, and include that in the change's tasks. Its "Before and after" table records what ADR 0105 moved.

## Status deck

`docs/deck/` is the source of the project status slide deck: `deck.json` (title, slide order, sections, fonts), `deck.css` (the shared dark neon theme), and one `slides/<id>.html` per slide. It is published as a Claude Slides artifact (slug `93255b8f-9a4f-44eb-a92a-46e8f1d3c6ed`).

- Update the matching slides in the same change when you alter what they describe: the memory map (`memmap`, `planes`), kernal routines or zero page (`kernal`, `kcall`), aux banks and the memory manager (`mmwhy`, `mmregs`), the monitor (`monitor`, `moninside`), the hardware design (`hwmap`, `hwbank`, `hwfind`), the examples (`examples`, `xmas`), vi (`vi`, `viinside`), the OS shell or syscalls (`os`, `syscalls`), or the overall status (`glance`, `next`).
- Keep the numbers on `glance` true (opcodes, kernal entry points, 6502 line count, ADR count). Keep `next` current: what has shipped, what just landed, and what comes next.
- Each slide file is one bare `<section id="<id>">` that matches its file name. Style with classes from `deck.css`, not inline colors. Use US spelling.
- Always republish the artifact in the same change as the slide edits, without asking first. Publish only the files you changed.

## OpenSpec token cost

The OpenSpec skills are committed in `.agents/skills/` and linked from `.claude/skills/`; cloud sessions install the pinned CLI at start ([ADR 0058](docs/adr/0058-project-openspec-skills.md)). These rules bind propose, apply, and archive in this repo. They do not skip required OpenSpec steps.

- Load one OpenSpec skill per request. Do not paste CLI JSON, schema tutorials, or `context`/`rules` into chat or artifacts.
- Inspect with targeted reads or grep. Do not ingest the whole tree to write a change.
- **Propose:** capable model. Fetch `openspec instructions` once per artifact. Keep proposal, deltas, design, and tasks short. Stop after planning.
- `make run` (which also reads `/dev/tty`), `make hello`/`make ttt`, and a plain `go65` launch open a Fyne text window. To look things up from a terminal (for example, to dump kernal memory), pipe input to `go65 -headless`, which opens no window and prints to stdout; add `-cycles n` for a program that never ends and `-screenshot file.png` to see the screen ([ADR 0084](docs/adr/0084-headless-mode-and-screenshots.md)), or `-video file.mp4` to record it ([ADR 0117](docs/adr/0117-record-video-with-ffmpeg.md)). While proposing, leave any check that needs new code as a task, so it runs as a Go test.
- **Apply:** faster/cheaper model when tasks are checkbox-ready. Read planning files once per run. Confirm checkboxes from disk; rerun apply JSON only if task lines may have moved, or once at the end. Run `make test`, `make lint`, `make bdd`, and `make rust` on the integration task, not after every task. Use a stronger model if flags, decode, or GO are unclear.
- **Archive:** faster/cheaper model. Re-read main specs only for MODIFIED capabilities. Fetch specs instructions once if syncing. Keep the sync prompt short.
- If this chat cannot switch models, say so in one line and continue. If you spawn a subagent for apply or archive of a finished plan, use a fast/cheap model.
