# project-readme Specification

## Purpose

A new reader can learn what sixfiveohtwo is, how to start the monitor, and where to look next without reading the source first.

## Requirements

### Requirement: README names the simulator and how to run it
The repository MUST include a root `README.md` that states the project is a MOS NMOS 6502 simulator with an Apple IIe–style hex monitor, and MUST say how to run it with the pinned Rust toolchain. It MUST state that `six` with no files starts the machine at the resident monitor, not a host REPL. It MUST document `six -h` (or `-help`) and that `six` assembles and runs one or more `.asm` files then exits. It MUST name `six` with `examples/ttt.asm`.

#### Scenario: A reader opens the repository
- **WHEN** someone opens the project root
- **THEN** `README.md` describes the simulator and how to start it with Cargo

#### Scenario: Assembly files
- **WHEN** a reader looks for how to run a host assembly file
- **THEN** the README shows `six` with an `.asm` path such as `examples/hello-world.asm`
- **AND** the README names `-h` or `-help`

#### Scenario: Tic-tac-toe via `six`
- **WHEN** a reader looks for how to run tic-tac-toe
- **THEN** the README shows `six` with `examples/ttt.asm`

### Requirement: README lists monitor commands
The README MUST name the monitor prompt and the main commands: examine, deposit, assemble, registers, GO, disassemble, and quit. It MUST say that a successful assemble stays in line-entry at the next address until an empty line.

#### Scenario: Command list
- **WHEN** a reader looks for how to use the `*` prompt
- **THEN** the README lists examine, deposit, assemble, registers, GO, disassemble, and quit
- **AND** the README says assemble continues at the next address

### Requirement: README describes public layout
The README MUST name the crates `six` as the launch, `monitor` as the host adapter, `cpu` with its opcode family modules, `computer`, `text`, `display` and `assemble`.

#### Scenario: Layout
- **WHEN** a reader looks for where code lives
- **THEN** the README names the launch, monitor adapter, processor, instruction modules, text-page helpers, display formatter, and assembler

### Requirement: README states NMOS opcode coverage
The README MUST state that legal documented NMOS opcodes are implemented, and that the simulator is not a 65C02 and does not execute undocumented encodings. It MUST NOT paste the full opcode catalog or the ADR bodies.

#### Scenario: Coverage statement
- **WHEN** a reader wants to know which opcodes run
- **THEN** the README says the legal NMOS set is implemented without embedding that catalog

### Requirement: README says how to test
The README MUST say how to run the tests.

#### Scenario: Test commands
- **WHEN** a reader wants to run checks
- **THEN** the README names `make test` and `make check`

### Requirement: README says how to run Gherkin
The README MUST name `make bdd` and MUST name `features/` as the Gherkin directory.

#### Scenario: BDD command
- **WHEN** a reader wants to run behavior scenarios
- **THEN** the README names `make bdd` and `features/`

### Requirement: README names the text page
The README MUST state that an 80×24 packed glyph-and-color page occupies text bank `$0400`–`$12FF` (aux bank 1) and MUST name `crates/text` as the host helpers for that page.

#### Scenario: Text page in the README
- **WHEN** a reader looks for where screen memory lives
- **THEN** the README names text bank `$0400`–`$12FF` and `crates/text`

### Requirement: README names the display and Lorem example
The README MUST name `crates/display` as the host display for the text page, MUST name the text window as how operators see colored glyph RAM and type keys for RDKEY, and MUST name `examples/lorem.asm` as a colored Lorem Ipsum sample.

#### Scenario: Display and example in the README
- **WHEN** a reader looks for how to see the text page
- **THEN** the README names `crates/display`, the text window, window keys, and `examples/lorem.asm`

### Requirement: README or docs show the memory map
The project MUST document the 64KiB main layout and the three aux banks: OS buffers `$0400`–`$07FF`, programs from `$0800`, the I/O page `$D000`–`$D0FF` with `BANKSEL` `$D070`, and the ROM `$D100`–`$FFFF` in main; glyphs `$0400`–`$0B7F`, colors `$0B80`–`$12FF`, and the RGBA table `$1300`–`$16FF` in bank 1; hires page 1 in bank 2 and page 2 in bank 3.

#### Scenario: Memory map is documented
- **WHEN** a reader looks for where RAM regions live
- **THEN** `docs/memory-map.md` names `$0800` for programs, `$D000` as the I/O page, and `$D100`–`$FFFF` as ROM
- **AND** it names bank 1 `$0400`–`$0B7F`, `$0B80`–`$12FF`, and `$1300`, and banks 2 and 3 as the hires pages

### Requirement: README names the assembler and kernal
The README MUST name the host assembler, kernal text source, and `examples/lorem.asm`. It MUST name SETCOL, GETCOL, SETPAL, GETPAL, and RND with their JSR addresses. It MUST name `examples/ttt.asm`.

#### Scenario: Assembler in the README
- **WHEN** a reader looks for how to assemble a program
- **THEN** the README names the assembler and `examples/lorem.asm`

#### Scenario: Color kernal in the README
- **WHEN** a reader looks for kernal text I/O
- **THEN** the README names SETCOL `$FFD8`, GETCOL `$FFDB`, SETPAL `$FFDE`, and GETPAL `$FFE1`

#### Scenario: RND and tic-tac-toe in the README
- **WHEN** a reader looks for RND or the game example
- **THEN** the README names RND `$FFE4` and `examples/ttt.asm`

### Requirement: README names WRAP
The README MUST name WRAP and its JSR address `$FFCF`.

#### Scenario: WRAP in the README
- **WHEN** a reader looks for kernal text I/O
- **THEN** the README names WRAP `$FFCF`

### Requirement: README names the color-wheel example
The README MUST name `examples/wheel.asm` as a program that fills one palette color and walks that slot through the visible spectrum, violet to red, until a key.

#### Scenario: Wheel in the README
- **WHEN** a reader looks for palette animation
- **THEN** the README names `examples/wheel.asm`

### Requirement: README names the Game of Life example
The README MUST name `examples/life.asm` as a program that runs Conway’s Game of Life from a Gosper glider gun on a 50×23 board beside a 26-column rules panel until a key.

#### Scenario: Life in the README
- **WHEN** a reader looks for a full-screen Life demo
- **THEN** the README names `examples/life.asm`
- **AND** it mentions the 50-column board and rules panel

### Requirement: README names the NMOS cycle table
The README MUST say that legal NMOS instruction cycle costs follow the MOS 6502 tables as published at https://www.masswerk.at/6502/6502_instruction_set.html. It MUST NOT paste that catalog.

#### Scenario: Cycle reference in the README
- **WHEN** a reader wants to know where instruction cycle counts come from
- **THEN** the README names the masswerk 6502 instruction set page

### Requirement: README names bitmap kernal entries
The README MUST name TEXT `$FFC0`, GRAPH `$FFC3`, BCLS `$FFC6`, and HPLOT `$FFC9`. It MUST name the two 320×200 8 bpp hires pages in aux banks 2 and 3, IIe-style RAMWRT, `BANKSEL`, and `PAGE2` as the shown page.

#### Scenario: Bitmap in the README
- **WHEN** a reader looks for kernal graphics
- **THEN** the README names GRAPH `$FFC3`, the hires pages in aux banks 2 and 3, and `BANKSEL`

### Requirement: README names assembler include and kernal include
The README MUST name `.include` and MUST name `include/kernal.asm` as the shared kernal and zero-page constants for programs.

#### Scenario: README mentions include
- **WHEN** a reader opens the README
- **THEN** they see `.include` and `include/kernal.asm`

### Requirement: README names orbits and kernal math
The README MUST name `examples/orbits.asm` as a Sun–Earth–Jupiter bitmap demo, MUST name FOVAL `$FF00`, and MUST name UDIV `$FFB6`, SDIV `$FFB9`, and USQRT `$FFBC`.

#### Scenario: Orbits in the README
- **WHEN** a reader looks for a gravity demo
- **THEN** the README names `examples/orbits.asm`
- **AND** it names FOVAL and the divide/sqrt kernal entries

### Requirement: README says how to install the app
The README MUST say how to install the macOS app from its disk image, how to allow it at the first start, where its files are, and that `make dmg` builds it.

#### Scenario: Blocked at the first start
- **WHEN** a reader's Mac blocks the downloaded app
- **THEN** the README names the steps in System Settings that open it

### Requirement: README says how to uninstall the app
The README MUST say how to remove the macOS app and what it keeps outside of itself, and that the folder in Documents holds the user's own files.

#### Scenario: Keep the files
- **WHEN** a reader wants to remove the app and keep what they made
- **THEN** the README tells them which folder to leave
