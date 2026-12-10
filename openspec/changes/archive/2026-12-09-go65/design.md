# Design

## Context

See proposal.md for why. Node already splits launch (`index.js`), computer, monitor host, CPU (`cpu.js` + `cpu/*.js`), assembler, and ANSI display. `cpu/` is JavaScript, so a Go package cannot occupy that directory. Firmware source stays in `rom/*.asm`. ADR 0001 pins tools in `mise.toml`; coverage floors live in ADR 0007 (90% lines / 80% branches on processor and launch). Go 1.27.5 is the current stable release.

## Goals / Non-Goals

**Goals:**

- Same machine semantics as Node, in idiomatic Go, with a `main` that only creates the computer and starts `$F000`.
- Dual tree in one repo until Node is deleted later.
- Video mode + documented bitmap plane so a windowed rasterizer can land without moving text memory.

**Non-Goals:**

- Deleting or wrapping Node (no cgo/Node FFI).
- Porting Cucumber; Go uses `testing` table tests.
- A complete bitmap rasterizer or GPU window in this change.
- Copying a named VIC-II, Apple II, or TED register map.

## Decisions

### 1. Module and package layout

`go.mod` module `github.com/codemonkeyking/sixtyfiveohtwo`, `go 1.27`.

| Path | Role |
| --- | --- |
| `cmd/go65` | `main`: `computer.New()`, `monitor.Start`, stdin/stdout |
| `internal/cpu` | Public-to-the-module processor (`New`, `ExecuteBytes`, `RunFromMemory`, …) |
| `internal/cpu/{registers,flags,branches,math,control}` | Opcode families; tests import `internal/cpu` only |
| `internal/assemble` | Host assembler |
| `internal/computer` | Firmware load, palette, hosted GO/pause |
| `internal/monitor` | Host adapter (keys, files, GO pump) |
| `internal/text`, `internal/display` | Text planes, ANSI formatter |
| `internal/video` | Mode + bitmap contract |
| `firmware.go` (package `firmware` at repo root) | `//go:embed rom/kernal.asm rom/monitor.asm` (embed cannot `../` from `internal/`) |

**Alternative:** a `go/` subdirectory module. Rejected: two modules and split mise/CI for little gain.

**Alternative:** name the processor package `cpu` at repo root. Rejected: collides with `cpu/*.js`.

### 2. Processor shape

`CPU` is a struct: `A,X,Y,S,PC byte/uint16`, bool flags, `Cycles uint64`, `Memory [65536]byte`. Wrap with `& 0xffff`. Methods on `*CPU` (idiomatic vs Node’s plain functions). Errors are `error` values naming the offending byte; on failure the CPU is left as it was (decode before mutate, or snapshot). Opcode table is a `[256]handler` filled by family `init`/`Register` into `internal/cpu` only.

### 3. Assembler and firmware

Port `assemble.js` behavior (origin, labels, macros, NMOS mnemonics) in Go so `rom/*.asm` is the single source. Computer reads embedded source, assembles into the CPU map, inits palette. **Alternative:** shell out to Node. Rejected: Go must run without Node.

### 4. Launch and session

`cmd/go65` stays under ~30 lines, matching `index.js`. Monitor commands stay in `rom/monitor.asm`. Host fills `$27` at `$FD0C`, pauses at RDKEY/YIELD, same limits as `computer.js`.

### 5. Video

`internal/video`: `ModeText` (default) and `ModeBitmap`. Text stays glyphs `$0400`–`$0B7F`, color `$D800`–`$DF7F`, palette `$E000`–`$E03F`. Bitmap contract (this change documents and exposes sizes; no full blit): 320×200, 1 bit per pixel, 8000 bytes at `$2000`–`$3F3F`, RGB via the same 16-entry palette (foreground/background from a later color byte; document as reserved). Mode is a field on the computer/video state, not a new MMIO chip yet, so kernal.asm does not change.

Display in this change: ANSI `FormatTextPage` like `display.js`. Windowed backend (Ebiten/SDL) is a follow-on that implements the raster contract.

### 6. Toolchain, tests, coverage

`mise.toml`: `go = "1.27.5"` plus `golangci-lint` as a mise tool. `gofmt -l` must be empty; `.golangci.yml` enables `gofmt`, `govet`, `staticcheck`, `errcheck`. Tests: `testing`, table-driven, `_test.go` next to packages. Coverage: `go test ./internal/cpu/... ./internal/computer ./internal/assemble ./cmd/go65 -covermode=atomic -coverprofile` and fail under **90% statements**. Go’s tool does not report branch coverage like Node; match **80% branches** by covering both sides of flag/wrap/error branches in tests and treating `-covermode=atomic` statement coverage as the enforced floor. Document that in the ADR. CI: `setup-go` 1.27.5 (or `mise install`) plus existing Node jobs. Husky: after Node checks, run the documented Go test and lint commands.

No new Go module dependencies unless stdlib cannot assemble, embed, or test; golangci-lint stays a tool, not an import. ADR for mise Go pin, dual runtime, and coverage.

## Risks / Trade-offs

- [Assembler drift vs `assemble.js`] → Port with the same `rom/*.asm` and golden encode tests; Node assembler remains until deletion.
- [No native branch coverage] → Statement floor 90%; explicit two-path tests for flags, wrap, and errors.
- [`main` untested like `index.js`] → Keep `cmd/go65` tiny; session logic lives in `internal/monitor`.
- [JS + Go in one repo] → `internal/` avoids `cpu/` collision; README names both trees.

## Migration Plan

Land Go beside Node. Default docs mention both launches. Do not switch the npm `main` field. Rollback is deleting the Go tree and mise `go` pin. Later change removes Node.

## Open Questions

None that affect this change. Window toolkit (Ebiten vs other) waits for the graphics-window follow-on.
