# Tasks

## 1. Toolchain and module

- [x] 1.1 Pin `go = "1.27.5"` and `golangci-lint` in `mise.toml`, add `go.mod` (`github.com/codemonkeyking/sixtyfiveohtwo`, `go 1.27`), `.golangci.yml` (`gofmt`, `govet`, `staticcheck`, `errcheck`), and ADR 0040 (mise Go pin) plus an ADR index row; verify `mise exec -- go version` reports `go1.27.5`
- [x] 1.2 Add a documented Go test/coverage command (90% statements on `internal/cpu`, `internal/computer`, `internal/assemble`, `cmd/go65`) and a lint command (`gofmt -l` empty, `golangci-lint run`); verify both commands exist and the coverage gate fails a stub under 90%

## 2. Processor

- [x] 2.1 Add `internal/cpu` with `CPU`, `New`, wraparound memory, `ExecuteBytes` erroring on unimplemented opcodes without mutating state; verify `go test ./internal/cpu` covers unknown opcode and wrap
- [x] 2.2 Register register-family opcodes (load/store, TAX/TAY/TXA/TYA/TSX/TXS) via `internal/cpu/registers`; tests import only `internal/cpu`; verify LDA `A9 42` and store/index cases match Node flags
- [x] 2.3 Register flags, branches, math, and control families the same way; verify `go test ./internal/cpu` and a count of 151 legal opcodes each executing
- [x] 2.4 Port `ParseHexBytes`, `FormatState`, `Disassemble`, `CallFromMemory`, `RunFromMemory` (GO limits, BRK, unimplemented stop); verify GO/RTS/BRK and listing-does-not-execute tests pass

## 3. Assembler and firmware

- [x] 3.1 Port origin, labels, macros, and NMOS encode to `internal/assemble`; verify immediate LDA, forward labels, macros, and unchanged memory on bad source
- [x] 3.2 Add root `firmware.go` with `//go:embed rom/kernal.asm rom/monitor.asm`; verify tests read those files without Node

## 4. Computer, text, video

- [x] 4.1 Implement `internal/computer` (`New` assembles firmware, default palette, hosted GO/pause at `$FD0C`/`$F7F0`); verify `$F000` holds the monitor and `$E000` is initialized
- [x] 4.2 Port text-page helpers and ANSI `FormatTextPage`; verify 24×80 `"Hi"` with palette colors and no register mutation
- [x] 4.3 Add `internal/video` with default text mode, bitmap mode setter, and documented 320×200 1bpp plane `$2000`–`$3F3F`; verify default text, bitmap select leaves CPU registers unchanged, and `docs/memory-map.md` names the bitmap region

## 5. Monitor host and launch

- [x] 5.1 Port the host adapter to `internal/monitor` (RDKEY fill bit 7, files, GO pump, no host command parse); verify RDKEY `$27` tests and that examine/deposit/GO are not dispatched in Go
- [x] 5.2 Add `cmd/go65` that only constructs the computer and starts `$F000` (TTY banner optional); verify `gofmt` and that `main.go` does not parse monitor command lines

## 6. Checks and docs

- [x] 6.1 Add GitHub Actions jobs for Go tests with coverage and Go lint/format; keep existing Node jobs; verify the workflow file lists both
- [x] 6.2 Run Go test and lint from the pre-commit hook alongside Node checks; verify the hook script invokes both
- [x] 6.3 Update README (both launches, Go layout, `go test` command), `docs/adr/README.md`, and `AGENTS.md` for the Go tree; verify README names `node index.js` and `go65`

## 7. Integration

- [x] 7.1 Run `npm test`, `npm run lint`, `npm run test:bdd`, `npm run audit`, the Go test/coverage command, and `golangci-lint run`; verify all exit 0

## Workflow follow-up

- Archive the change after review.
- A later change can add a windowed rasterizer (Ebiten or similar) against the bitmap contract and retire the Node tree.
