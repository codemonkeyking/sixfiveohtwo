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

## Layout

| Path | Role |
| --- | --- |
| `index.js` | Readline session |
| `monitor.js` | Hex-monitor commands |
| `cpu.js` | Public processor: state, decode, execute, GO |
| `cpu/` | Opcode families (registers, flags, branches, math, control) |
| `text.js` | 80×24 packed glyph+color page at `$0400`–`$12FF` (text-aware programs load at `$1300`) |
| `docs/missing-6502-opcodes.md` | Implemented vs still-missing official opcodes |
| `docs/adr/` | Architecture decisions |

Tests and step definitions import `cpu.js`, `monitor.js`, and `text.js`; they do not spawn the session.

## Tests

```sh
mise exec -- npm test
mise exec -- npm run test:bdd
```

Unit tests use `node:test` (with coverage on `cpu.js`, `cpu/*.js`, and `index.js`). Cucumber covers monitor and instruction behavior a programmer would recognize at the prompt.
