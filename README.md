# sixtyfiveohtwo

A MOS NMOS 6502 simulator with an Apple IIe–style hex monitor. You deposit bytes into a 64KiB address space, inspect memory and registers, and GO until RTS, BRK, or an unimplemented opcode.

It is a partial NMOS 6502: legal documented opcodes only, not 65C02 and not undocumented encodings. Decimal mode is not implemented.

## Run

Needs [mise](https://mise.jdx.dev/) for Node 26.14.0 and npm 12.2.3 (`mise.toml`).

```sh
mise exec -- node index.js
```

On a terminal the session prints `6502 monitor` and prompts with `*`.

## Monitor

| Command | What it does |
| --- | --- |
| `800` | Examine one address |
| `800.80F` | Dump a range |
| `800: A9 42 60` | Deposit bytes (does not run them) |
| `R` | Print A, N, Z, PC, and cycle total |
| `G 800` or `800G` | Run from that address |
| `S 800.801 image.bin` | Save a memory range to a host file |
| `L 800 image.bin` | Load a host file into memory |
| `X` or `Q` | Quit |

GO returns to the `*` prompt on RTS (as if the call had returned), BRK, or an unknown opcode.

## Memory

64KiB, addresses wrap. Glyphs `$0400`–`$0B7F`, fg/bg indices `$D800`–`$DF7F`, RGBA palette `$E000`–`$E03F`. Text-aware programs load at `$0C00`. Details: [docs/memory-map.md](docs/memory-map.md).

```
$0000 ZP  $0100 stack  $0400 glyphs  $0C00 programs  $D800 indices  $E000 RGBA
```

```mermaid
flowchart LR
  zp["$0000 ZP"] --> st["$0100 stack"] --> glyphs["$0400 glyphs"] --> load["$0C00+"] --> colors["$D800 indices"] --> pal["$E000 RGBA"]
```

## Layout

| Path | Role |
| --- | --- |
| `index.js` | Readline session |
| `monitor.js` | Hex-monitor commands |
| `cpu.js` | Public processor: state, decode, execute, GO |
| `cpu/` | Opcode families (registers, flags, branches, math, control) |
| `text.js` | Glyphs `$0400`–`$0B7F`, color indices `$D800`–`$DF7F`, RGBA palette `$E000`–`$E03F` |
| `display.js` | Formats that page as 24 ANSI lines (not used by the `*` monitor) |
| `examples/lorem.js` | Fills the 80×24 page with Lorem Ipsum in different palettes and prints `formatTextPage` |
| `docs/memory-map.md` | 64KiB map and text-page cell layout |
| `docs/missing-6502-opcodes.md` | Implemented vs still-missing official opcodes |
| `docs/adr/` | Architecture decisions |

Tests and step definitions import `cpu.js`, `monitor.js`, and `text.js`; they do not spawn the session.

## Tests

```sh
mise exec -- npm test
mise exec -- npm run test:bdd
```

Unit tests use `node:test` (with coverage on `cpu.js`, `cpu/*.js`, and `index.js`). Cucumber covers monitor and instruction behavior a programmer would recognize at the prompt.
