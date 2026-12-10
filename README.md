# sixtyfiveohtwo

A MOS NMOS 6502 simulator with an Apple IIe–style hex monitor. You deposit bytes into a 64KiB address space, inspect memory and registers, and GO until RTS, BRK, or an unimplemented opcode.

Legal documented NMOS opcodes are implemented. It is not a 65C02 and it does not execute undocumented encodings. Decimal mode is not implemented.

## Run

Needs [mise](https://mise.jdx.dev/) for Node 26.14.0, npm 12.2.3, and Go 1.27.5 (`mise.toml`).

```sh
mise exec -- node index.js
mise exec -- go run ./cmd/go65
mise exec -- go run ./examples lorem
```

`node index.js` and `go65` each create the computer and launch the resident monitor at `$F000`. They are not a JavaScript REPL: typed bytes go to RDKEY, and the ROM prints `*`. On a TTY the host also prints `6502 monitor`. Node remains until the Go host replaces it.

## Monitor

| Command | What it does |
| --- | --- |
| `800` | Examine one address |
| `800.80F` | Dump a range |
| `800: A9 42 60` | Deposit bytes (does not run them) |
| `800: LDA #01` | Assemble one instruction (hex operands; optional `$`); stays at the next address until an empty line |
| `R` | Print A, N, Z, PC, and cycle total |
| `G 800` or `800G` | Run from that address |
| `S 800.801 image.bin` | Save a memory range to a host file |
| `L 800 image.bin` | Load a host file into memory |
| `D 800` or `D 800.80F` | List instructions at an address or range |
| `X` or `Q` | Quit |

GO returns to the `*` prompt on RTS (as if the call had returned), BRK, an unknown opcode, or Ctrl+C (`SIGINT`). Ctrl+C at the `*` prompt ends the session.

## Memory

64KiB, addresses wrap. Glyphs `$0400`–`$0B7F`, fg/bg indices `$D800`–`$DF7F`, RGBA palette `$E000`–`$E03F`. Text-aware programs load at `$0C00`. Monitor `$F000`–`$F7FF`. Kernal text I/O `$F800`–`$FFEF` (CHROUT `$FFD2`, RSCROLL `$FFD5`, SETCOL `$FFD8`, GETCOL `$FFDB`, SETPAL `$FFDE`, GETPAL `$FFE1`, RND `$FFE4`, RDKEY `$FD0C`, CLS `$FFE7`, SCROLL `$FFEA`, PLOT `$FFED`). Line buffer `$0200`. Key latch `$27`. Map: [docs/memory-map.md](docs/memory-map.md). Routines: [docs/kernal.md](docs/kernal.md).

```
$0000 ZP  $0100 stack  $0200 line  $0400 glyphs  $0C00 programs  $D800 indices  $E000 RGBA  $F000 monitor  $F800 kernal
```

```mermaid
flowchart LR
  zp["$0000 ZP"] --> st["$0100 stack"] --> line["$0200 line"] --> glyphs["$0400 glyphs"] --> load["$0C00+"] --> colors["$D800 indices"] --> pal["$E000 RGBA"] --> mon["$F000 monitor"] --> kern["$F800 kernal"]
```

## Layout

| Path | Role |
| --- | --- |
| `Makefile` | `make help` — tests, lint, and `go run ./cmd/go65` |
| `cmd/go65` | Go launch: creates the computer and starts `$F000` |
| `internal/cpu` | Go processor (tests import this package, not opcode families) |
| `index.js` | Node process that creates the computer and launches `$F000` |
| `monitor.js` | Host adapter for the resident monitor |
| `cpu.js` | Public processor: state, decode, execute, GO, disassemble |
| `cpu/` | Opcode families (registers, flags, branches, math, control) |
| `computer.js` | Machine: CPU, kernal, monitor ROM, and default `$E000` palette |
| `assemble.js` | Two-pass host assembler (labels, origin, macros) |
| `load.js` / `internal/load` | Load an assembly file into a computer and GO from `$0C00` |
| `text.js` | Glyphs `$0400`–`$0B7F`, color indices `$D800`–`$DF7F`, RGBA palette `$E000`–`$E03F` |
| `display.js` | Formats that page as 24 ANSI lines; `clearTerminal` erases the host screen |
| `examples/` | `go run ./examples lorem` (also `scroll`, `rscroll`, `hello`, `ttt`) |
| `rom/kernal.asm` | CHROUT `$FFD2`, RSCROLL `$FFD5`, SETCOL `$FFD8`, GETCOL `$FFDB`, SETPAL `$FFDE`, GETPAL `$FFE1`, RND `$FFE4`, RDKEY `$FD0C`, CLS `$FFE7`, SCROLL `$FFEA`, PLOT `$FFED`; assembled at computer create |
| `rom/monitor.asm` | Resident hex monitor at `$F000` |
| `examples/lorem.asm` | Lorem Ipsum at `$0C00`; JSRs CHROUT |
| `examples/lorem.js` | Loads `lorem.asm`, GO, prints `formatTextPage` (Go: `make lorem`) |
| `examples/scroll.asm` | Numbered rows, then SCROLL; BRK between frames |
| `examples/scroll.js` | Reprints the page after each BRK so SCROLL is visible |
| `examples/rscroll.asm` | Numbered rows, then RSCROLL; BRK between frames |
| `examples/rscroll.js` | Reprints the page after each BRK so RSCROLL is visible |
| `examples/hello.asm` | Lorem fill, SCROLL off, then `Hello, World!` |
| `examples/hello.js` | Plays hello.asm with terminal erase between frames |
| `examples/ttt.asm` | Tic-tac-toe at `$0C00`; computer O first, keys 1–9 |
| `examples/ttt.js` | Reprints the page at each RDKEY pause |
| `docs/memory-map.md` | 64KiB map and text-page cell layout |
| `docs/kernal.md` | JSR table, zero page, and clobbers for kernal text I/O |
| `docs/adr/` | Architecture decisions |

Tests and step definitions import `cpu.js`, `monitor.js`, `computer.js`, and `text.js`; they do not spawn the session.

## Tests

```sh
make help
mise exec -- make test-node
mise exec -- make test-bdd
mise exec -- make test-go
```

Unit tests use `node:test` (with coverage on `cpu.js`, `cpu/*.js`, and `index.js`). Cucumber covers monitor and instruction behavior a programmer would recognize at the prompt. Go tests use `testing` with a 90% statement floor (`make test-go`).
