# Proposal

## Why

The simulator exists only as a Node.js program. A Go implementation named **go65**, pinned with mise, is the long-term host: a small `main`, the same NMOS 6502 machine, and a display that can grow from 80×24 text into bitmap and mixed modes like other 6502 eight-bit machines. Node stays until that replacement is complete.

## What Changes

- Pin Go `1.27.5` (latest stable as of 2026-12-08) in `mise.toml` beside Node and npm.
- Add a Go module that ports CPU, computer, assembler, monitor host adapter, and ANSI text-page formatter with the same public behaviors as the Node packages.
- Keep `cmd/go65` as a thin launch: create the computer and start `$F000`. Command parsing stays in `rom/monitor.asm`.
- Keep the Node tree (`index.js`, `cpu.js`, tests, Cucumber) unchanged in behavior.
- Require Go unit tests, `gofmt`, `golangci-lint`, and coverage floors matching Node (90% statements, 80% branches where the toolchain reports them) on the Go processor and launch packages.
- Add pull-request and local commands for those Go checks.
- Introduce a video surface in Go: current 80×24 glyph/color text mode on day one; a mode register and raster contract for later bitmap/hires/mixed modes. Full graphics rasterization is specified, not fully implemented in this change.
- Record the dual-runtime and Go layout in ADRs and the README.

## Capabilities

### New Capabilities

- `go-processor`: Go public CPU API (`Create`, execute, GO, disassemble, hex parse, state format), instruction families, 64KiB wrap, unimplemented opcodes leave state unchanged.
- `go-host`: Go computer (kernal + monitor ROM, default palette), shared `rom/*.asm`, host assembler, firmware-owned monitor session, minimal `main`.
- `video-modes`: Host display for 80×24 colored text now; programmable text vs bitmap (and later mixed) modes modeled on 6502 eight-bit video, without copying one commercial VIC/II or Apple II chip.

### Modified Capabilities

- `processor-modules`: Node still imports `cpu.js`; Go callers import the `cpu` package, not instruction-family packages.
- `pull-request-checks`: PRs and local hooks MUST also run Go tests, lint, format, and coverage.
- `project-readme`: README MUST name both `node index.js` and `go65`, the Go layout, and how to run Go tests.

## Impact

- New: `go.mod`, `internal/` packages (`cpu`, `computer`, `assemble`, `monitor`, `text`, `display`, `video`), `cmd/go65`, Go tests, golangci config, mise `go`.
- Unchanged: Node sources, `rom/`, existing Cucumber/JS unit tests as the Node contract.
- CI: extra jobs; Husky/pre-commit runs Go checks when Go sources exist.
- Later: Node deletion is out of scope; graphics raster and a windowed GPU/CPU framebuffer follow `video-modes`.
