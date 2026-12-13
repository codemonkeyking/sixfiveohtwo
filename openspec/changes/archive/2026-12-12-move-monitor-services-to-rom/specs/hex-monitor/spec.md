## ADDED Requirements

### Requirement: CLS clears the screen and shows the registers
The command `CLS` MUST select text mode, set `PACKCOL` to `$70`, blank the 80×24 page in `$70`, and home the cursor. It MUST then print the register line on row 0, a CR, and the `* ` prompt on row 1. It MUST NOT change the operator registers, flags, program counter, cycle total, or palette.

#### Scenario: CLS after colored output
- **GIVEN** the monitor runs in the text window, the page holds earlier output, and `PACKCOL` is `$1E`
- **WHEN** the operator enters `CLS`
- **THEN** row 0 starts with the register line in color `$70`
- **AND** row 1 starts with `* ` in color `$70`
- **AND** rows 2–23 are blank in color `$70`

#### Scenario: CLS leaves bitmap mode
- **GIVEN** `VIDMOD` is `$01`
- **WHEN** the operator enters `CLS`
- **THEN** `VIDMOD` is `$00`

#### Scenario: CLS keeps the operator state
- **GIVEN** a reset processor and the operator ran `G 800` with `$0800` holding `A9 42 60`
- **WHEN** the operator enters `CLS`
- **THEN** the accumulator remains `$42`
- **AND** the register line on row 0 shows `A=$42`

### Requirement: CLS is matched as a whole line
`CLS` MUST be recognized only as the whole line, with optional trailing spaces. A bare `C` MUST still examine address `$000C`.

#### Scenario: C alone is still an address
- **GIVEN** memory `$000C` holds `$5A`
- **WHEN** the operator enters `C`
- **THEN** the monitor prints `$000C: 5A`

### Requirement: Listing and line assembly run in firmware
`D`, colon-mnemonic deposits, line-entry continuation, and hex deposits MUST be done by resident 6502 code without a host request.

#### Scenario: No host request for D
- **GIVEN** a host that records YIELD requests
- **WHEN** the operator enters `D 800.810` and `800: LDA #01`
- **THEN** no YIELD request was made

### Requirement: Firmware listing matches the processor listing
Each `D` row MUST be byte-for-byte the same as the processor's `Disassemble` output for that address.

#### Scenario: Every documented opcode lists as the processor lists it
- **GIVEN** memory from `$0800` holds each documented NMOS opcode followed by operand bytes
- **WHEN** the operator enters `D` over that range
- **THEN** each printed row equals the processor's listing for that row

### Requirement: Firmware line assembly chooses modes as the file assembler does
A one-line instruction MUST encode to the same bytes as the file assembler for the same source. An operand of `$00`–`$FF` MUST use the zero-page form when the mnemonic has one, except for `JMP` and `JSR`. A branch operand is a target address. A target out of range MUST be rejected as a bad assemble deposit.

#### Scenario: Zero-page and absolute forms
- **WHEN** the operator enters `800: LDA 10`
- **AND** then enters `LDA 1234`
- **THEN** memory `$0800`–`$0801` is `$A5 $10`
- **AND** memory `$0802`–`$0804` is `$AD $34 $12`

#### Scenario: Branch to an address
- **WHEN** the operator enters `800: BNE 810`
- **THEN** memory `$0800`–`$0801` is `$D0 $0E`

#### Scenario: Branch out of range
- **WHEN** the operator enters `800: BNE 900`
- **THEN** the monitor reports an error
- **AND** memory `$0800` remains `$00`

### Requirement: The computer loads the monitor extension at $D000
Creating a computer MUST place the monitor extension (opcode tables, disassembler, mini-assembler, `CLS`) in `$D000`–`$D7FF`. It MUST NOT overlap the kernal, the monitor, the editor, the color page at `$D800`, or the palette.

#### Scenario: Extension bytes are present
- **WHEN** a computer is created
- **THEN** memory `$D000` is not `$00`
- **AND** no firmware image writes above `$D7FF` and below `$D800` except the color page

### Requirement: A and RUN refuse the monitor extension
`A path` and `RUN path` MUST reject a file that writes any byte in `$D000`–`$D7FF`, the same way they reject writes at `$E400` and above. Memory MUST be unchanged and nothing MUST run.

#### Scenario: Assembling over the extension
- **GIVEN** `x.asm` has origin `$D000` and one `NOP`
- **WHEN** the operator enters `A x.asm`
- **THEN** the monitor reports `assembly writes firmware at $D000`
- **AND** memory `$D000` is unchanged

### Requirement: Monitor requests do not change the video mode
The monitor and editor MUST make host requests through a request byte that is not `VIDMOD` (`$28`). Entering a monitor command, GO, RUN, S, L, A, or E MUST NOT write `$28`, except where the command selects a video mode (`CLS`, and the return after GO or RUN).

#### Scenario: GO runs in the current video mode
- **GIVEN** `$0800` holds `A5 28 85 50 60` (`LDA $28`, `STA $50`, `RTS`) and `VIDMOD` is `$00`
- **WHEN** the operator enters `G 800`
- **THEN** memory `$50` is `$00`

### Requirement: The monitor returns in text mode after GO or RUN
When a GO or RUN program stops for any reason, the monitor MUST set `VIDMOD` to `$00` before it prints the register line.

#### Scenario: Program leaves bitmap mode on
- **GIVEN** `b.asm` calls `KGRAPH` and returns
- **WHEN** the operator enters `RUN b.asm`
- **THEN** `VIDMOD` is `$00`
- **AND** the register line is on the text page

## MODIFIED Requirements

### Requirement: The monitor runs in the text window when one opens
With no files, when a text window opens the monitor session MUST read keys from the window and show its output on the window's 80×24 page. The page MUST start blank in light gray on black, drawn by the firmware's clear routine, not written by the host. A terminal session MUST NOT clear the page, so memory in `$0400`–`$0B7F` survives. It MUST NOT write to the terminal. When no window opens, the session MUST stay on the terminal.

#### Scenario: Edit from the window
- **GIVEN** a text window opens for a session with no files
- **WHEN** the operator types `E t.asm`, changes the file, and enters `:wq`
- **THEN** the window showed the `*` prompt and the editor page
- **AND** the file holds the change and nothing was written to the terminal

#### Scenario: The firmware draws the start page
- **GIVEN** a computer whose text page holds non-blank glyphs and colors
- **WHEN** the monitor session starts in the text window
- **THEN** before the first key wait every glyph cell is a space and every color cell is `$70`
- **AND** `PACKCOL` is `$70` and the cursor is at column 0, row 0
- **AND** the operator registers and cycle total are unchanged
