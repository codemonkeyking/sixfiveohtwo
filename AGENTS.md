# AGENTS.md

Guardrails for working on sixtyfiveohtwo, a 6502 simulator. `index.js` creates the Node computer and launches the resident monitor at `$F000`. `cmd/go65` is the Go launch. `rom/monitor.asm` is the hex monitor in upper memory. `monitor.js` / `internal/monitor` are host adapters. `cpu.js` / `internal/cpu` are the public processors. `computer.js` / `internal/computer` are the machines. Opcode handlers live in `cpu/*.js` and `internal/cpu/{registers,flags,branches,math,control}`. Read `docs/adr/README.md` before changing the runtime, module system, test stack, memory model, or public CPU API.

## Node.js

- Stay on the toolchain in `mise.toml`: Node 26.14.0, npm 12.2.3, Go 1.27.5, and golangci-lint. Run commands with `mise exec` when the shell is not already activated.
- This package is an ES module (`"type": "module"`). Use `import` and include the `.js` extension on relative imports.
- Keep stdin and stdout in `index.js` and `cmd/go65` only as launch: create the computer and start `$F000`. Command parsing lives in `rom/monitor.asm`. `monitor.js` / `internal/monitor` feed keys, files, GO, and the session pump. Processor behavior stays in pure functions that tests can call without starting the session.
- Memory is a 64KiB `Uint8Array`. Addresses are 16-bit and wrap.
- Throw `Error` with the offending value in the message. Leave the processor unchanged when a byte sequence cannot be executed.
- Prefer `node:` built-ins. Add a dependency only when the standard library cannot do the job, and record that choice in an ADR.
- Match the style already in the file you are editing. Name exports. Keep modules focused enough to test without a harness.
- Commit subjects are a capitalized imperative sentence (why, not a Conventional Commits prefix), optional trailing period, at most 120 characters. Husky `commit-msg` runs commitlint.

## SOLID

Apply these to the simulator, not as layers for their own sake.

- **Single responsibility.** One module owns one reason to change. Decode and execute live in `cpu.js`. Instruction families live in `cpu/` (registers, flags, branches, math, control). Monitor commands live in `rom/monitor.asm`. The host adapter lives in `monitor.js`. `index.js` only creates the computer and launches the monitor.
- **Open/closed.** Add an opcode by registering a handler in the matching `cpu/` module. Keep `executeBytes` as the stable entry point.

  ```js
  const opcodes = new Map([
    [
      0xa9,
      opcodeRow(2, 2, function (cpu, operand) {
        loadAccumulator(cpu, operand);
      }, "incomplete LDA #oper (A9 needs an operand byte)")
    ]
  ]);
  ```

- **Liskov substitution.** Anything that stands in for the processor accepts the same `createCpu` state and `executeBytes(cpu, bytes)` contract, including flags and program-counter wrap.
- **Interface segregation.** Export the operations callers use (`createCpu`, `executeBytes`, `callFromMemory`, `runFromMemory`, `parseHexBytes`, `formatState`, `disassemble`, `handleLine`). Keep decode tables and flag updates internal.
- **Dependency inversion.** The launch entry and host adapter depend on the processor functions. The processor does not import the monitor, assembler, stdin, or the test runner. `computer.js` loads kernal ROM, the monitor image, and the default `$E000` palette onto a `createCpu` machine.

## Tests

Unit tests pin branches and edge cases. Cucumber scenarios pin behavior a reader of the simulator would recognize. A scenario describes an outcome; a unit test describes a case that is awkward to phrase as behavior. Keep both in the same change when both levels are affected.

### Unit tests: `node:test`

- Put files in `test/**/*.test.js`.
- Import `describe` and `test` from `node:test`, and `assert` from `node:assert/strict`.
- Call `cpu.js` and `monitor.js` directly. Do not spawn the session.
- Cover flags, memory writes, wraparound, and inputs that must leave the processor unchanged.
- Run `npm test` and leave it passing. It runs `node --test` with coverage and fails under 90% lines, 80% branches, or 90% functions on `cpu.js`, `cpu/*.js`, and `index.js`.
- Go tests live next to packages as `*_test.go`. Import `internal/cpu`, not opcode family packages. Run `make test-go` (90% statements on `internal/cpu`, `internal/computer`, `internal/assemble`, `internal/load`, `cmd/go65`) and `make lint-go`. `make help` lists targets. Go example runners are `go run ./examples lorem|scroll|rscroll|hello|ttt` (or `make lorem` and the matching targets).

```js
import assert from "node:assert/strict";
import { test } from "node:test";
import { createCpu, executeBytes } from "../cpu.js";

test("LDA #$00 sets the zero flag", () => {
  const cpu = createCpu();
  executeBytes(cpu, [0xa9, 0x00]);
  assert.equal(cpu.a, 0x00);
  assert.equal(cpu.z, true);
  assert.equal(cpu.n, false);
});
```

### BDD: Cucumber

- Use `@cucumber/cucumber` for conceptual behavior: instructions, addressing modes, and sequences a programmer would enter at the REPL.
- Features live in `features/**/*.feature`. Step definitions live in `features/step_definitions/`.
- Write steps in simulator language (accumulator, flags, memory, program counter). Steps call the same public API as the unit tests.
- One scenario, one behavior. Leave hex-parser rejects, wrap arithmetic, and "state did not change" cases to `node:test` unless the behavior is part of the story.
- Run `npm run test:bdd`. Add that script, pointing at `cucumber-js`, in the same change that adds the first feature.
- Introduce Cucumber with an ADR if the dependency is not already recorded.

```gherkin
Feature: Immediate load
  Scenario: Loading zero sets the zero flag
    Given a reset processor
    When I execute the hex bytes "A9 00"
    Then the accumulator is $00
    And the zero flag is set
    And the negative flag is clear
```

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

Current records: [0001](docs/adr/0001-pin-the-toolchain-with-mise.md), [0002](docs/adr/0002-use-es-modules.md), [0003](docs/adr/0003-separate-the-processor-from-the-repl.md), [0004](docs/adr/0004-node-test-and-cucumber.md), [0005](docs/adr/0005-track-instruction-cycles.md), [0006](docs/adr/0006-require-pull-request-checks.md), [0007](docs/adr/0007-husky-and-coverage.md), [0008](docs/adr/0008-javascript-hex-monitor.md), [0009](docs/adr/0009-stack-rts-brk-and-go.md), [0010](docs/adr/0010-host-file-memory-images.md), [0011](docs/adr/0011-carry-and-relative-branches.md), [0012](docs/adr/0012-overflow-flag-branches-and-nop.md), [0013](docs/adr/0013-absolute-addressing-and-binary-adc-sbc.md), [0014](docs/adr/0014-split-cpu-instruction-modules.md), [0015](docs/adr/0015-commitlint-commit-messages.md), [0016](docs/adr/0016-index-register-load-store.md), [0017](docs/adr/0017-indexed-load-store.md), [0018](docs/adr/0018-arithmetic-and-binary.md), [0019](docs/adr/0019-clear-set-and-transfers.md), [0020](docs/adr/0020-jmp-jsr-stack-rti.md), [0021](docs/adr/0021-character-memory.md), [0022](docs/adr/0022-foreground-background-nibbles.md), [0023](docs/adr/0023-split-glyph-and-color-planes.md), [0024](docs/adr/0024-rgba-palette-table.md), [0025](docs/adr/0025-host-assembler-and-kernal.md), [0026](docs/adr/0026-call-from-memory.md), [0027](docs/adr/0027-computer-loads-kernal.md), [0028](docs/adr/0028-computer-default-palette.md), [0029](docs/adr/0029-kernal-scroll.md), [0030](docs/adr/0030-kernal-cls.md), [0031](docs/adr/0031-kernal-plot.md), [0032](docs/adr/0032-kernal-rscroll.md), [0033](docs/adr/0033-resident-hex-monitor.md), [0034](docs/adr/0034-firmware-owned-monitor-session.md), [0035](docs/adr/0035-break-from-go.md), [0036](docs/adr/0036-monitor-disassemble.md), [0037](docs/adr/0037-monitor-assemble.md), [0038](docs/adr/0038-kernal-color-and-palette.md), [0039](docs/adr/0039-kernal-rnd.md).

## OpenSpec token cost

These rules bind propose, apply, and archive in this repo. They do not skip required OpenSpec steps.

- Load one OpenSpec skill per request. Do not paste CLI JSON, schema tutorials, or `context`/`rules` into chat or artifacts.
- Inspect with targeted reads or grep. Do not ingest the whole tree to write a change.
- **Propose:** capable model. Fetch `openspec instructions` once per artifact. Keep proposal, deltas, design, and tasks short. Stop after planning.
- **Apply:** faster/cheaper model when tasks are checkbox-ready. Read planning files once per run. Confirm checkboxes from disk; rerun apply JSON only if task lines may have moved, or once at the end. Run `npm test`, lint, BDD, and audit on the integration task, not after every task. Use a stronger model if flags, decode, or GO are unclear.
- **Archive:** faster/cheaper model. Re-read main specs only for MODIFIED capabilities. Fetch specs instructions once if syncing. Keep the sync prompt short.
- If this chat cannot switch models, say so in one line and continue. If you spawn a subagent for apply or archive of a finished plan, use a fast/cheap model.
