# Design

## Context

See proposal.md Why. There is no root README. `package.json` says “Reads bytes from a file and executes them.” The session is `node index.js` with prompt `* ` (ADR 0008). Toolchain is mise Node 26.14.0. Opcode gaps live in `docs/missing-6502-opcodes.md`. Processor public API is `cpu.js`; handlers are in `cpu/`.

## Goals / Non-Goals

**Goals:**
- One short README a person can scan
- Accurate npm description

**Non-Goals:**
- Tutorials, 6502 ISA reference, or copying AGENTS.md
- An ADR (docs-only, reversible)

## Decisions

### README lives at the repo root

GitHub and `npm` show that file. Sections, in order: title and one-paragraph pitch; requirements (`mise`); run (`mise exec -- node index.js`); monitor commands as a compact table; layout; coverage (link the catalog); tests (`npm test`, `npm run test:bdd`).

Monitor commands to list: `addr` / `addr.addr` examine, `addr: bytes` deposit, `R`, `G addr` / `addrG`, `S start.end path`, `L addr path`, `X`/`Q`. Mention GO stops on RTS, BRK, or unimplemented opcode.

### Point at existing docs instead of restating them

Link `docs/missing-6502-opcodes.md` and `docs/adr/README.md`. Do not list every implemented opcode in the README.

### Rewrite `package.json` description only

Keep name, scripts, and license. Description should match the pitch, e.g. a hex-monitor NMOS 6502 simulator.

## Risks / Trade-offs

- [README goes stale as opcodes land] → Keep coverage as a link to the catalog the unit test already pins.
- [Command table drifts from `monitor.js`] → List only commands that exist today; apply should re-read `handleLine`.

## Migration Plan

Add README and edit description in one change.

## Open Questions
