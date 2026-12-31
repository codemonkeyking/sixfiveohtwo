# AGENTS.md

Guardrails for working on sixfiveohtwo, a 6502 simulator. `crates/six` creates the computer and launches the resident monitor at `$F000`. `rom/monitor.asm` is the hex monitor in upper memory. `crates/monitor` is the host adapter. `crates/cpu` is the public processor. `crates/computer` is the machine. Opcode handlers live in `crates/cpu/src/{registers,flags,branches,math,control}.rs`. Read `docs/adr/README.md` before changing the runtime, module system, test stack, memory model, or public CPU API.

## Rust

- Stay on the toolchain in `mise.toml`: Rust 1.100.1 and `cargo-llvm-cov`. Run commands with `mise exec` when the shell is not already activated.
- Crates are in `crates/`: `assemble`, `cc`, `clock`, `compare`, `computer`, `cpu`, `dap`, `dcc`, `debug`, `display`, `keyboard`, `load`, `loconet`, `monitor`, `movie`, `osfs`, `rom`, `serial`, `six`, `sound`, `speaker`, `text`, `tty`, `video` and `window`; `bundle` prepares what the macOS app holds (`make dmg`, [ADR 0150](docs/adr/0150-an-app-for-macos.md)); `soundtest` and `testroot` have what tests share, `examples` the tests of the C examples, and `features` what runs `features/` and the c-testsuite. ADR [0134](docs/adr/0134-rust-processor-core-and-bus.md) to [0142](docs/adr/0142-rust-is-the-only-host.md) explain them, [0191](docs/adr/0191-a-debugger-for-c.md) and [0192](docs/adr/0192-an-editor-debugs-a-program.md) `debug` and `dap`, and [0201](docs/adr/0201-a-port-to-a-model-railroad.md) `dcc` and `loconet`, which must not depend on the machine. `compare` measures other processors for `docs/processors.md` ([0205](docs/adr/0205-a-comparison-of-processors.md)); the machine stays an NMOS 6502.
- Keep stdin and stdout in `crates/six` only as launch: parse its flags (`six -h` lists them) and optional `.asm` paths, create the computer, GO loaded files and exit, boot the OS shell when `-root` is given, or start the monitor when no files are given. Command parsing lives in `rom/monitor.asm`. `crates/monitor` feeds keys, files, GO, and the session pump. Processor behavior stays in functions that tests can call without starting the session.
- Memory is 64KiB (`MEMORY_SIZE`). Addresses are 16-bit and wrap.
- Return an error with the offending value in the message. Leave the processor unchanged when a byte sequence cannot be executed.
- No `unsafe`. Prefer the standard library. Add a dependency only when it cannot do the job, and record that choice in an ADR.
- `rom/rom.bin` and the images `mcc`, `mcg65`, `cpp`, `asm`, `cc`, `run` and `make` in `examples/bin` are built from their sources by `make tools` (ADR [0159](docs/adr/0159-no-more-cc65.md), [0161](docs/adr/0161-prebuilt-rom-image.md)). Run it after an edit of `rom/*.asm`, those tools, `examples/src/` or a header in `examples/lib/mcc/`, and commit the images with the sources. The `.asm` files of `examples/lib/mcc/` are packed from `examples/src/lib/` ([ADR 0164](docs/adr/0164-programs-get-what-they-use.md)): edit them there.
- Match the style already in the file you are editing. Keep crates focused enough to test without a harness.
- Commit subjects are a capitalized imperative sentence (why, not a Conventional Commits prefix), optional trailing period, at most 120 characters.
- Example and include `.asm` files follow [ADR 0049](docs/adr/0049-documented-asm-includes.md): comments, `.include` of `include/kernal.asm`, and `=` names for immediates and addresses, of any length but not the name of an instruction ([ADR 0124](docs/adr/0124-names-of-any-length.md)). The mini-C library in `examples/src/lib/` defines its own kernal names instead ([ADR 0086](docs/adr/0086-mini-c-compiler.md)).

## SOLID

Apply these to the simulator, not as layers for their own sake.

- **Single responsibility.** Decode and execute live in `crates/cpu`, with a module for each instruction family. Monitor commands live in `rom/monitor.asm`. The host adapter lives in `crates/monitor`. `crates/six` only creates the computer and launches the monitor.
- **Open/closed.** Add an opcode as a row in the table of its family: opcode, bytes, cycles, mnemonic, mode, the error for missing operand bytes, and what it does. A duplicate does not compile. Keep `execute_bytes` as the stable entry point.

  ```rust
  0xa9 2 2 "LDA" Imm "incomplete LDA #oper (A9 needs an operand byte)" => { read load_a }
  ```

- **Liskov substitution.** Anything that stands in for the processor's memory implements `Bus`, and keeps the contract of `execute_bytes`, including flags and program-counter wrap.
- **Interface segregation.** Export the operations callers use (`Cpu::new`, `execute_bytes`, `call_from_memory`, `run_from_memory`, `parse_hex_bytes`, `format_state`, `disassemble`). Keep decode tables and flag updates internal.
- **Dependency inversion.** The launch entry and host adapter depend on the processor functions. The processor does not import the monitor, assembler, stdin, or the test runner. `crates/computer` loads the ROM image and the default `$1300` palette onto a processor.

## Tests

Add functionality test-first (TDD). For each behavior, write the failing test before the code that makes it pass: run it and see it fail for the expected reason, write the smallest change that passes, then refactor with the tests green. The same order applies to the scenarios in `features/` and to bug fixes, which start with a test that reproduces the bug. In an OpenSpec change, order each task's test before its implementation.

C and assembly of `examples/` follow the same order, with tests in their own language: write a test in `examples/test/name_test.c` or `name_test.asm`, see it fail with `make tdd T=test/name_test.c`, make it pass, and run `make tdd` for all; `make coverage` shows which lines they reach ([docs/testing.md](docs/testing.md), [ADR 0183](docs/adr/0183-tests-in-the-machine.md)). Pictures, sound, timing and sessions are tested from Rust and `features/`.

Unit tests pin branches and edge cases. Keep them in the `tests/` of their crate, and only tests of what is private in `src/`. Call processor functions directly. Do not spawn the session. Cover flags, memory writes, wraparound, and inputs that must leave the processor unchanged. A new step of a feature goes into `crates/features/src/steps.rs`.

Prefer certainty to assumptions and guesses: check what is so before you rely on it or report it. Never sleep to avoid a race, neither in a test nor in the code. Wait for the event (a channel, a `Condvar`, a blocking read, the end of a thread), or ask for the state until it is right. A timeout may only make a test fail ([ADR 0193](docs/adr/0193-no-sleep-against-races.md)).

The pre-commit hook runs only the gates the staged files can affect ([ADR 0080](docs/adr/0080-path-aware-local-gates.md)); `GATES=all git commit` runs every gate, and CI runs only the jobs the changed files can affect ([ADR 0081](docs/adr/0081-path-aware-ci.md)). The table is in [ADR 0142](docs/adr/0142-rust-is-the-only-host.md) and `scripts/gates.sh`.

Run `make test` (90% of lines in `crates/`, and the C examples), `make lint` (rustfmt and clippy), `make bdd` (`features/`, and the c-testsuite if it has been fetched) and `make specs` (the strict check of OpenSpec, [ADR 0199](docs/adr/0199-a-strict-check-of-the-specs.md)), or `make check` for all four at once. `make functional` and `make c-testsuite` fetch and require their tests. Follow a gate with `tail -f target/gate/*.log`, or give it `LIVE=1`; a test that began and did not end is stuck ([ADR 0194](docs/adr/0194-tests-that-show-how-far-they-are.md)). `make help` lists targets. Examples run as `cargo run --release -p six -- examples/ttt.asm` (or `make hello` / `make ttt`). `make run` boots the OS shell with `examples/` mounted as `/`; its `mon` command enters the hex monitor.

```rust
#[test]
fn lda_zero_sets_z() {
    let mut c = Cpu::new();
    c.execute_bytes(&[0xa9, 0x00]).unwrap();
    assert_eq!((c.core.a, c.core.z, c.core.n), (0, true, false));
}
```

## Merging and the admin override

The `main` ruleset on GitHub requires a pull request with passing checks. Repository admins can override it to merge a pull request. That override is for the human. **An agent must never use it without checking with the human first**, for that pull request, each time.

- This covers `gh pr merge --admin`, the same merge through the API or the website, and any change to the ruleset or its bypass list.
- A failing, missing or slow check is not a reason to override. Report it and ask.
- Approval to commit, push, open a pull request, or merge one in the normal way is not approval to override.

## Architecture decision records

Every architectural decision is an ADR in `docs/adr/`. The index is `docs/adr/README.md`. That index is the only list; update it in the same change as the record.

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

Look a record up by its title in the index. Those that most changes touch:

| Record | What |
|---|---|
| [0049](docs/adr/0049-documented-asm-includes.md), [0124](docs/adr/0124-names-of-any-length.md) | How `.asm` files are written |
| [0065](docs/adr/0065-lightweight-os.md), [0110](docs/adr/0110-shell-in-bin.md), [0144](docs/adr/0144-second-part-of-the-shell.md) | The OS, and the shell and its two parts |
| [0067](docs/adr/0067-aux-video-banks.md), [0105](docs/adr/0105-io-page-low-and-rom-from-d000.md), [0158](docs/adr/0158-ram-under-the-rom.md) | The banks, the I/O page and the ROM |
| [0080](docs/adr/0080-path-aware-local-gates.md), [0102](docs/adr/0102-faster-local-gates.md) | The commit gates |
| [0086](docs/adr/0086-mini-c-compiler.md), [0091](docs/adr/0091-mini-c-overlays.md), [0159](docs/adr/0159-no-more-cc65.md), [0206](docs/adr/0206-a-compiler-in-two-halves.md) | mini-C, its segments, how the tools build themselves, and its two halves with the form between them |
| [0134](docs/adr/0134-rust-processor-core-and-bus.md) to [0142](docs/adr/0142-rust-is-the-only-host.md) | The Rust host, one record for each part |
| [0161](docs/adr/0161-prebuilt-rom-image.md) | The ROM image |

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
- Keep the text of a requirement to 500 characters, with one behavior; `make specs` fails otherwise.
- Inspect with targeted reads or grep. Do not ingest the whole tree to write a change.
- **Propose:** capable model. Fetch `openspec instructions` once per artifact. Keep proposal, deltas, design, and tasks short. Stop after planning.
- `make run` (which also reads `/dev/tty`), `make hello`/`make ttt`, and a plain `six` launch open a text window. To look things up from a terminal (for example, to dump kernal memory), pipe input to `six -headless`, which opens no window and prints to stdout; add `-cycles n` for a program that never ends and `-screenshot file.png` to see the screen ([ADR 0084](docs/adr/0084-headless-mode-and-screenshots.md)), or `-video file.mp4` to record it ([ADR 0117](docs/adr/0117-record-video-with-ffmpeg.md)). While proposing, leave any check that needs new code as a task, so it runs as a test.
- **Apply:** faster/cheaper model when tasks are checkbox-ready. Read planning files once per run. Confirm checkboxes from disk; rerun apply JSON only if task lines may have moved, or once at the end. Run `make check` on the integration task, not after every task. Use a stronger model if flags, decode, or GO are unclear.
- **Archive:** faster/cheaper model. Re-read main specs only for MODIFIED capabilities. Fetch specs instructions once if syncing. Keep the sync prompt short.
- If this chat cannot switch models, say so in one line and continue. If you spawn a subagent for apply or archive of a finished plan, use a fast/cheap model.
