# hex-monitor Specification

## Purpose

Gives an operator an Apple IIe– and C64-inspired hex monitor: inspect memory, deposit bytes at an address, and read processor state without treating typed hex as instructions to run.

## Requirements

### Requirement: The session is a hex monitor
The program MUST present a hex monitor prompt written by the resident routine at `$F000` through `$FDED`. Typed characters MUST be monitor commands performed by that routine, which reads each character with `RDKEY`. The monitor MUST NOT execute a line as a 6502 instruction stream. The host MUST NOT print the prompt or dispatch commands from a line event.

#### Scenario: Prompt is shown
- **WHEN** the program starts on a terminal
- **THEN** it prints a monitor prompt

#### Scenario: A bare instruction stream is not executed
- **GIVEN** a reset processor
- **WHEN** the operator enters `A9 42`
- **THEN** the monitor reports that the line is not a valid command
- **AND** the accumulator remains $00
- **AND** the program counter remains $0000
- **AND** the cycle total remains 0

### Requirement: The process launches the resident monitor
Starting the program MUST create the computer, set the program counter to `$F000`, and run the resident routine until quit. It MUST NOT parse typed lines as monitor commands in the host.

#### Scenario: Launch leaves the CPU in the monitor
- **WHEN** the program starts
- **THEN** the processor is running from `$F000`
- **AND** the host is not reading commands with a line parser

### Requirement: Keyboard bytes fill RDKEY
While the monitor waits at `$FD0C` with `$27` empty, each host input byte MUST be stored at `$27` with bit 7 set. The host MUST resume without resetting the program counter.

#### Scenario: A typed line reaches the ROM buffer
- **GIVEN** the program is waiting in the monitor
- **WHEN** the operator types `10` and return
- **THEN** memory `$0200` is `$31`
- **AND** memory `$0201` is `$30`

### Requirement: An address dumps one byte
A line that is a 16-bit hex address MUST print that address and the single byte stored there. Addresses MUST wrap at 16 bits. An optional `$` prefix MUST be accepted.

#### Scenario: Examine a zero-page location
- **GIVEN** memory $0010 holds $42
- **WHEN** the operator enters `10`
- **THEN** the monitor prints address $0010 and the byte $42

#### Scenario: Examine with a dollar prefix
- **GIVEN** memory $C000 holds $EA
- **WHEN** the operator enters `$C000`
- **THEN** the monitor prints address $C000 and the byte $EA

### Requirement: A range dumps consecutive bytes
A line of the form `start.end` MUST print every byte from `start` through `end` inclusive, wrapping at 16 bits. Each printed row MUST begin with the address of its first byte.

#### Scenario: Dump eight bytes
- **GIVEN** memory $0A00 through $0A07 holds $A9 $42 $85 $10 $A9 $00 $A5 $10
- **WHEN** the operator enters `A00.A07`
- **THEN** the monitor prints those eight bytes starting at address $0A00

#### Scenario: A dump wraps the address space
- **GIVEN** memory $FFFF holds $AA and memory $0000 holds $BB
- **WHEN** the operator enters `FFFF.0000`
- **THEN** the monitor prints $AA at $FFFF and $BB at $0000

### Requirement: A colon deposits hex bytes
A line of the form `address: bytes` MUST write each parsed byte into memory in order, starting at `address`, wrapping at 16 bits. Bytes aimed at the ROM `$D000`–`$FFFF` MUST leave memory unchanged, as any processor store there does. The deposit MUST NOT change the accumulator, flags, program counter, or cycle total.

#### Scenario: Poke a short program
- **GIVEN** a reset processor
- **WHEN** the operator enters `A00: A9 42`
- **THEN** memory $0A00 is $A9
- **AND** memory $0A01 is $42
- **AND** the accumulator remains $00
- **AND** the cycle total remains 0

#### Scenario: Deposit wraps the address space
- **GIVEN** a reset processor
- **WHEN** the operator enters `FFFF: AA BB`
- **THEN** memory $FFFF is unchanged
- **AND** memory $0000 is $BB

### Requirement: A colon mnemonic deposits one instruction
A line of the form `address: instruction` whose payload is one documented NMOS instruction MUST write that instruction’s bytes at `address`, wrapping at 16 bits, and MUST NOT execute them. Immediate and address operands MUST be hex; an optional `$` prefix MUST be accepted. `#01` MUST encode as `$A9 $01`. Hex byte deposits MUST still write parsed bytes and MUST NOT assemble or enter line-entry.

#### Scenario: Immediate LDA without dollar
- **GIVEN** a reset processor
- **WHEN** the operator enters `A00: LDA #01`
- **THEN** memory $0A00 is $A9
- **AND** memory $0A01 is $01
- **AND** the accumulator remains $00
- **AND** the cycle total remains 0

#### Scenario: Immediate LDA with dollar
- **GIVEN** a reset processor
- **WHEN** the operator enters `A00: LDA #$00`
- **THEN** memory $0A00 is $A9
- **AND** memory $0A01 is $00

#### Scenario: Hex deposit is unchanged
- **GIVEN** a reset processor
- **WHEN** the operator enters `A00: A9 42`
- **THEN** memory $0A00 is $A9
- **AND** memory $0A01 is $42
- **AND** the accumulator remains $00
- **AND** the cycle total remains 0

### Requirement: Assemble echoes bytes and opens line-entry
After a successful assemble, the monitor MUST print `$addr: ` and the instruction bytes, then `$next: ` with no `*` prompt, where `next` is the address after those bytes, wrapping at 16 bits. It MUST then wait for a line whose payload is deposited at `next`.

#### Scenario: LDA #$42 opens the next address
- **GIVEN** a reset processor
- **WHEN** the operator enters `A00: LDA #$42`
- **THEN** memory $0A00 is $A9
- **AND** memory $0A01 is $42
- **AND** the monitor prints `$0A00: A9 42`
- **AND** the monitor prints `$0A02: `

#### Scenario: The next line assembles at the continued address
- **GIVEN** a reset processor
- **AND** the operator entered `A00: LDA #$42`
- **WHEN** the operator enters `RTS`
- **THEN** memory $0A02 is $60
- **AND** the monitor prints `$0A02: 60`
- **AND** the monitor prints `$0A03: `

### Requirement: Empty line leaves assemble line-entry
An empty line while line-entry is open MUST close line-entry, MUST NOT write memory, and MUST return to the `*` prompt.

#### Scenario: Return with no payload
- **GIVEN** a reset processor
- **AND** the operator entered `A00: LDA #$42`
- **WHEN** the operator enters an empty line
- **THEN** memory $0A02 remains $00
- **AND** the monitor is at the `*` prompt

### Requirement: A bad assemble deposit is rejected
A mnemonic with no address while line-entry is closed, a payload that is not one documented instruction, or an instruction the assembler cannot encode MUST be rejected. Memory and registers MUST be unchanged. The error MUST be reported without printing a listing as if the command succeeded. If line-entry was open, it MUST close and return to `*`.

#### Scenario: Mnemonic without an address
- **GIVEN** a reset processor
- **WHEN** the operator enters `LDA #01`
- **THEN** the monitor reports an error
- **AND** memory $0A00 remains $00
- **AND** the accumulator remains $00

#### Scenario: Unknown mnemonic
- **GIVEN** a reset processor
- **WHEN** the operator enters `A00: ZZZ`
- **THEN** the monitor reports an error
- **AND** memory $0A00 remains $00

#### Scenario: Bad continue closes line-entry
- **GIVEN** a reset processor
- **AND** the operator entered `A00: LDA #$42`
- **WHEN** the operator enters `ZZZ`
- **THEN** the monitor reports an error
- **AND** memory $0A02 remains $00

### Requirement: R prints processor state
The command `R` MUST print the current accumulator, negative flag, zero flag, program counter, and cycle total in the same form as the processor state line.

#### Scenario: Registers after reset
- **GIVEN** a reset processor
- **WHEN** the operator enters `R`
- **THEN** the monitor prints `A=$00 N=0 Z=0 PC=$0000 CYC=0`

### Requirement: GO runs memory until RTS
The commands `G addr` and `addrG` MUST start execution at `addr` in existing memory. GO MUST NOT copy a typed opcode stream into memory. GO MUST return when that routine executes RTS. After RTS, the monitor MUST restore the program counter to the value it had when GO was entered and print processor state.

#### Scenario: C64-style GO runs a deposited load
- **GIVEN** a reset processor
- **AND** memory $0A00 is $A9
- **AND** memory $0A01 is $42
- **AND** memory $0A02 is $60
- **WHEN** the operator enters `G A00`
- **THEN** the accumulator is $42
- **AND** the program counter is $0000
- **AND** the monitor prints `A=$42 N=0 Z=0 PC=$0000 CYC=8`

#### Scenario: Apple-style GO uses addrG
- **GIVEN** a reset processor
- **AND** memory $0A00 is $A9
- **AND** memory $0A01 is $00
- **AND** memory $0A02 is $60
- **WHEN** the operator enters `800G`
- **THEN** the accumulator is $00
- **AND** the zero flag is set
- **AND** the program counter is $0000

#### Scenario: GO runs a deposited absolute load
- **GIVEN** a reset processor
- **AND** memory $2000 is $42
- **AND** memory $0A00 is $AD
- **AND** memory $0A01 is $00
- **AND** memory $0A02 is $20
- **AND** memory $0A03 is $60
- **WHEN** the operator enters `G A00`
- **THEN** the accumulator is $42
- **AND** the program counter is $0000
- **AND** the cycle total is 10

### Requirement: GO returns to the monitor on BRK
When GO fetches BRK (`$00`), it MUST execute BRK, then return to the monitor without restoring the pre-GO program counter. The monitor MUST print processor state and report that BRK stopped execution.

#### Scenario: GO hits BRK after a load
- **GIVEN** a reset processor
- **AND** memory $0A00 is $A9
- **AND** memory $0A01 is $42
- **AND** memory $0A02 is $00
- **WHEN** the operator enters `G A00`
- **THEN** the accumulator is $42
- **AND** the program counter is $0A03
- **AND** the cycle total is 9
- **AND** the monitor reports that BRK stopped execution

### Requirement: GO returns to the monitor on an unknown opcode
When GO fetches an opcode that has no instruction, it MUST NOT execute that byte. The program counter MUST remain on that address. Earlier instructions in the same GO MUST stand. The monitor MUST print processor state and report the unimplemented opcode.

#### Scenario: GO hits unimplemented opcode $02
- **GIVEN** a reset processor
- **AND** memory $0A00 is $A9
- **AND** memory $0A01 is $42
- **AND** memory $0A02 is $02
- **WHEN** the operator enters `G A00`
- **THEN** the accumulator is $42
- **AND** the program counter is $0A02
- **AND** the cycle total is 2
- **AND** the monitor reports unimplemented opcode $02

### Requirement: Incomplete GO is rejected
A `G` line without an address MUST be rejected unless a program has stopped, and an `addrG` line whose address is missing MUST be rejected. Memory and registers MUST be unchanged.

#### Scenario: G without an address
- **GIVEN** a reset processor
- **WHEN** the operator enters `G`
- **THEN** the monitor reports an error
- **AND** the accumulator remains $00
- **AND** the cycle total remains 0

### Requirement: D lists one instruction
The command `D addr` MUST print one instruction starting at `addr`. The line MUST show the address, the instruction bytes, and the mnemonic with operand in assembler form. The listing MUST NOT execute the instruction or change registers, flags, the program counter, or the cycle total. An optional `$` prefix on the address MUST be accepted.

#### Scenario: List immediate LDA
- **GIVEN** a reset processor
- **AND** memory $0A00 is $A9
- **AND** memory $0A01 is $42
- **WHEN** the operator enters `D A00`
- **THEN** the monitor prints `$0A00: A9 42     LDA #$42`
- **AND** the accumulator remains $00
- **AND** the cycle total remains 0

### Requirement: D lists a range of instructions
A line of the form `D start.end` MUST list every instruction whose start address lies from `start` through `end` inclusive, wrapping at 16 bits. Each printed row MUST begin with that start address. A later instruction MAY read operand bytes past `end`.

#### Scenario: List three deposited bytes as two instructions
- **GIVEN** a reset processor
- **AND** memory $0A00 is $A9
- **AND** memory $0A01 is $42
- **AND** memory $0A02 is $60
- **WHEN** the operator enters `D A00.A02`
- **THEN** the monitor prints `$0A00: A9 42     LDA #$42`
- **AND** the monitor prints `$0A02: 60        RTS`

#### Scenario: A listing wraps the address space
- **GIVEN** a reset processor
- **AND** memory $FFFF holds $EA
- **AND** memory $0000 holds $60
- **WHEN** the operator enters `D FFFF.0000`
- **THEN** the monitor prints `$FFFF: EA        NOP`
- **AND** the monitor prints `$0000: 60        RTS`

### Requirement: D lists an unknown opcode as data
When the byte at an instruction start has no implemented instruction, that row MUST print `.BYTE` and the hex byte. The listing MUST NOT execute that byte. The next row MUST start at the following address.

#### Scenario: Unknown $02 in a listing
- **GIVEN** a reset processor
- **AND** memory $0A00 is $A9
- **AND** memory $0A01 is $42
- **AND** memory $0A02 is $02
- **AND** memory $0A03 is $60
- **WHEN** the operator enters `D A00.A03`
- **THEN** the monitor prints `$0A00: A9 42     LDA #$42`
- **AND** the monitor prints `$0A02: 02        .BYTE $02`
- **AND** the monitor prints `$0A03: 60        RTS`
- **AND** the accumulator remains $00

### Requirement: Incomplete D is rejected
A `D` line without an address MUST be rejected. Memory and registers MUST be unchanged.

#### Scenario: D without an address
- **GIVEN** a reset processor
- **WHEN** the operator enters `D`
- **THEN** the monitor reports an error
- **AND** the accumulator remains $00
- **AND** the cycle total remains 0

### Requirement: A bad command leaves state unchanged
A line that is not a valid examine, range dump, deposit, register, GO, disassemble, or quit command MUST be rejected. The processor and memory MUST be unchanged. The error MUST be reported without printing a dump, a listing, or a register line as if the command succeeded.

#### Scenario: Unknown command
- **GIVEN** memory $0010 holds $00
- **WHEN** the operator enters `M 10`
- **THEN** the monitor reports an error
- **AND** memory $0010 remains $00

#### Scenario: Incomplete deposit
- **GIVEN** a reset processor
- **WHEN** the operator enters `A00:`
- **THEN** the monitor reports an error
- **AND** memory $0A00 remains $00

### Requirement: The operator can leave the monitor
The commands `X`, `q`, `quit`, and `exit` MUST end the session.

#### Scenario: C64-style exit
- **WHEN** the operator enters `X`
- **THEN** the monitor session ends

#### Scenario: Quit word
- **WHEN** the operator enters `quit`
- **THEN** the monitor session ends

### Requirement: The computer loads the monitor at $F000
Creating a computer MUST place the monitor routine in `$F000`–`$F7FF`. That image MUST NOT occupy `$F800` or above.

#### Scenario: Monitor bytes sit below the kernal
- **WHEN** a computer is created
- **THEN** memory `$F000` is not `$00`
- **AND** memory `$F800` is kernal text

### Requirement: A command line comes from RDKEY
The resident routine MUST read the operator line by calling `$FD0C` until carriage return. It MUST store the line bytes, without the carriage return, at `$0200`.

#### Scenario: Examine leaves the line in the buffer
- **GIVEN** a reset processor
- **AND** memory `$0010` holds `$42`
- **WHEN** the operator enters `10`
- **THEN** memory `$0200` is `$31`
- **AND** memory `$0201` is `$30`

### Requirement: Monitor text is written through COUT
Dump lines, listing lines, the register line, and command errors MUST be written by calling `$FDED`.

#### Scenario: A one-byte dump is on the text page
- **GIVEN** a reset processor
- **AND** memory `$0010` holds `$42`
- **WHEN** the operator enters `10`
- **THEN** the glyph plane contains the text `$0010: 42`

### Requirement: The monitor routine is not charged to the operator
A command other than GO MUST leave the operator cycle total unchanged. GO MUST add only the cycles of the user program.

#### Scenario: Deposit does not keep the monitor's cycles
- **GIVEN** a reset processor
- **WHEN** the operator enters `A00: A9 42`
- **THEN** the cycle total remains 0

### Requirement: GO returns after a deposited JSR
When GO runs a deposited `JSR` whose subroutine ends in `RTS`, then a later `RTS` at the call site, the monitor MUST return as for a GO that never jumped: restore the pre-GO program counter and print processor state.

#### Scenario: GO JSR then RTS then RTS
- **GIVEN** a reset processor
- **AND** memory `$2000` is `$A9`
- **AND** memory `$2001` is `$42`
- **AND** memory `$2002` is `$60`
- **AND** memory `$0A00` is `$20`
- **AND** memory `$0A01` is `$00`
- **AND** memory `$0A02` is `$20`
- **AND** memory `$0A03` is `$60`
- **WHEN** the operator enters `G A00`
- **THEN** the accumulator is `$42`
- **AND** the program counter is `$0000`

### Requirement: Terminal arrow sequences become arrow keys
While the editor is open on a terminal, the sequences `ESC [ A`, `ESC [ B`, `ESC [ C`, and `ESC [ D` MUST reach the editor as one Up `$10`, Down `$0E`, Right `$15`, or Left `$08` key. A lone Escape MUST reach the editor as `$1B`, and Backspace (`$7F` or `$08` from the terminal) MUST reach it as `$7F`.

#### Scenario: Up arrow
- **WHEN** the terminal sends `ESC [ A` while the editor is open
- **THEN** the editor receives the single key `$10`

#### Scenario: Lone escape
- **WHEN** the terminal sends `ESC` with no following byte ready
- **THEN** the editor receives `$1B`

### Requirement: The monitor runs in the text window when one opens
With no files, when a text window opens the monitor session MUST read keys from the window and show its output on the window's 80×24 page. The page MUST start blank in light gray on black, drawn by the firmware's clear routine, not written by the host. A terminal session MUST NOT clear the page, so text bank `$0400`–`$0B7F` survives. It MUST NOT write to the terminal. When no window opens, the session MUST stay on the terminal.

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

### Requirement: Each monitor line starts at column 0 in the window
In the text window, the typed command, any output or error, and the next `* ` prompt MUST each start at column 0 of a new row.

#### Scenario: Unknown command in the window
- **GIVEN** the monitor runs in the text window
- **WHEN** the operator enters `zz`
- **THEN** row 0 shows `* zz`, row 1 shows `invalid command: zz`, and row 2 starts with `*`

### Requirement: Backspace erases the typed character
Backspace (`$7F` or `$08`) on the monitor line MUST remove the last typed character and clear it from the display, both on the text page and on a terminal. The window's Delete key and the terminal sequence `ESC [ 3 ~` MUST act as Backspace.

#### Scenario: Erase before Return
- **WHEN** the operator types `10X`, Backspace, and Return
- **THEN** row 0 shows `* 10` and the monitor dumps `$0010`

### Requirement: The monitor shows a cursor while it waits for a key
While the monitor's line reader waits at `RDKEY`, the color byte of the cell at `CURCOL`, `CURROW` MUST hold the monitor's text color (`PACKCOL`) with its foreground and background nibbles swapped. When the key arrives, the monitor MUST restore that cell's previous color byte before it echoes, erases, or ends the line. The glyph under the cursor MUST NOT change. Programs run with GO that call `RDKEY` themselves MUST NOT get a cursor from the monitor.

#### Scenario: Cursor after the prompt
- **GIVEN** the monitor runs with `PACKCOL` `$70`
- **WHEN** it prints `* ` on row 0 and waits for a key
- **THEN** text bank `$0B82` is `$07`

#### Scenario: Cursor follows typing
- **GIVEN** the monitor is waiting after `* ` on row 0
- **WHEN** the operator types `1`
- **THEN** text bank `$0B82` is back to its color before the cursor was drawn
- **AND** text bank `$0B83` is `$07`

#### Scenario: Cursor follows Backspace
- **GIVEN** the operator has typed `12` after `* ` on row 0
- **WHEN** the operator presses Backspace
- **THEN** text bank `$0B83` is `$07` and text bank `$0B84` is back to its previous color

#### Scenario: No cursor left after Return
- **WHEN** the operator enters `10` after `* ` on row 0
- **THEN** no cell on row 0 has color `$07`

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
- **GIVEN** a reset processor and the operator ran `G A00` with `$0A00` holding `A9 42 60`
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
`D`, colon-mnemonic deposits, line-entry continuation, and hex deposits MUST be done by resident 6502 code. The only host request that they make MUST be the one for the name of an address, and `D` MUST list without an answer to it.

#### Scenario: No host request for D
- **GIVEN** a host that records YIELD requests and answers none
- **WHEN** the operator enters `D A00.A10` and `A00: LDA #01`
- **THEN** no request but 37, for names, was made
- **AND** the listing and the deposit are complete

### Requirement: Firmware listing matches the processor listing
Each `D` row MUST be byte-for-byte the same as the processor's `Disassemble` output for that address.

#### Scenario: Every documented opcode lists as the processor lists it
- **GIVEN** memory from `$0A00` holds each documented NMOS opcode followed by operand bytes
- **WHEN** the operator enters `D` over that range
- **THEN** each printed row equals the processor's listing for that row

### Requirement: Firmware line assembly chooses modes as the file assembler does
A one-line instruction MUST encode to the same bytes as the file assembler for the same source. An operand of `$00`–`$FF` MUST use the zero-page form when the mnemonic has one, except for `JMP` and `JSR`. A branch operand is a target address. A target out of range MUST be rejected as a bad assemble deposit.

#### Scenario: Zero-page and absolute forms
- **WHEN** the operator enters `A00: LDA 10`
- **AND** then enters `LDA 1234`
- **THEN** memory `$0A00`–`$0A01` is `$A5 $10`
- **AND** memory `$0A02`–`$0A04` is `$AD $34 $12`

#### Scenario: Branch to an address
- **WHEN** the operator enters `A00: BNE A10`
- **THEN** memory `$0A00`–`$0A01` is `$D0 $0E`

#### Scenario: Branch out of range
- **WHEN** the operator enters `A00: BNE B00`
- **THEN** the monitor reports an error
- **AND** memory `$0A00` remains `$00`

### Requirement: Monitor requests do not change the video mode
The monitor and editor MUST make host requests through a request byte that is not `VIDMOD` (`$28`). Entering a monitor command, GO, or E MUST NOT write `$28`, except where the command selects a video mode (`CLS`, and the return after GO).

#### Scenario: GO runs in the current video mode
- **GIVEN** `$0A00` holds `A5 28 85 50 60` (`LDA $28`, `STA $50`, `RTS`) and `VIDMOD` is `$00`
- **WHEN** the operator enters `G A00`
- **THEN** memory `$50` is `$00`

### Requirement: The monitor returns in text mode after GO
When a GO program stops for any reason, the monitor MUST set `VIDMOD` to `$00` before it prints the register line.

#### Scenario: Program leaves bitmap mode on
- **GIVEN** `$0A00` holds `20 C3 FF 60` (`JSR KGRAPH`, `RTS`)
- **WHEN** the operator enters `G A00`
- **THEN** `VIDMOD` is `$00`
- **AND** the register line is on the text page

### Requirement: A bank prefix reaches the aux banks
An address written as `n/addr`, where `n` is 0–3, MUST name offset `addr` of aux bank `n`, and `0/addr` MUST name main memory. `n/start.end` MUST dump that bank range with each row starting `n/` and the address, `n/addr` MUST examine one byte, and `n/addr: bytes` MUST deposit into the bank. An address with no prefix MUST stay main memory. A malformed line MUST print `invalid command: ` and the line.

#### Scenario: Dump the text bank
- **GIVEN** text bank `$2000`–`$2001` holds `$48 $49`
- **WHEN** the operator enters `1/2000.2001`
- **THEN** the monitor prints `1/2000: 48 49`

#### Scenario: A dump wraps at the end of the bank
- **GIVEN** bank 2 offsets `$FFF8`–`$FFFF` hold `00`–`07` and `$0000`–`$0001` hold `08 09`
- **WHEN** the operator enters `2/FFF8.0001`
- **THEN** the monitor prints `2/FFF8: 00 01 02 03 04 05 06 07` and then `2/0000: 08 09`

#### Scenario: Deposit into hires page 2
- **WHEN** the operator enters `3/0: 0F`
- **THEN** bank 3 offset 0 is `$0F`
- **AND** main `$0000` is unchanged

#### Scenario: A bad bank is rejected
- **WHEN** the operator enters `4/400`, `1/G`, `1/12345`, `1/0: ZZ` or `1/0:`
- **THEN** the monitor reports an error: `invalid command: ` and the line
- **AND** registers and memory are unchanged

#### Scenario: The host serves no bank request
- **WHEN** the operator enters any bank line
- **THEN** the monitor never yields request 25

### Requirement: The monitor has no file commands
A line that begins with `A `, `RUN`, `L`, or `S` followed by a path or range MUST be rejected as an invalid command. It MUST NOT read or write a host file, and memory and registers MUST be unchanged. `S` with one address is a step.

#### Scenario: Former file commands are rejected
- **GIVEN** a monitor session and a file `hello.asm`
- **WHEN** the operator enters `A hello.asm`, `RUN hello.asm`, `L hello.asm`, or `S A00.AFF out.bin`
- **THEN** the monitor prints `invalid command: ` and the line
- **AND** memory is unchanged and `out.bin` does not exist

#### Scenario: Bare A still examines
- **WHEN** the operator enters `A`
- **THEN** the monitor dumps the byte at `$000A`

### Requirement: BP sets breakpoints
`BP address` MUST set a breakpoint, or take it away if there is one, and then list all, as `BP` alone does. There MUST be room for 8. `G` MUST stop before the instruction at a breakpoint runs, each time it is reached, without a change to the program's memory.

#### Scenario: A breakpoint in a loop
- **GIVEN** a loop that runs twice and a breakpoint in it
- **WHEN** the operator enters `G A00`, `G` and `G`
- **THEN** the first two print `break`, and the third runs to the end

### Requirement: S and N run one instruction
`S` MUST run the next instruction of a program that has stopped, and `S address` the one there. `N` MUST do the same, but run a `JSR` until its call returns. After a stop the monitor MUST print all registers and flags, and list the instruction that comes next.

#### Scenario: Step over a call
- **GIVEN** a program that has stopped at a `JSR`
- **WHEN** the operator enters `N`
- **THEN** the program counter is behind the `JSR` and the routine has run

### Requirement: A stopped program goes on as if it had not stopped
After a breakpoint, a step, `BRK` or the limit of instructions, `G`, `S` and `N` MUST go on with the registers, the zero page, the stack, the line buffer, the timer and the memory switches that the program had, except for the cursor and the color. Memory outside the cells of the monitor that the operator changes MUST stay changed. When nothing has stopped, `S`, `N` and `G` without an address MUST be rejected.

#### Scenario: The zero page of the program
- **GIVEN** a program that has filled the zero page and stopped at a breakpoint
- **WHEN** the operator lists memory and enters `G`
- **THEN** the program finds the bytes that it wrote

### Requirement: Addresses have names
After `mon` with an assembly or C source, `@name` MUST stand for the address of a label, a C function, or a constant from `$0100` up, wherever the monitor takes an address. An unknown name MUST be rejected. `D` MUST print the label of an address before its row, and the name of an address that an instruction has after it.

#### Scenario: A listing with names
- **GIVEN** a program with `JSR add` at its label `main`
- **WHEN** the operator enters `D @main`
- **THEN** the listing has `main:` and `JSR $0A08 ; add`

### Requirement: A program of GO gets keys
While a program that `G`, `S` or `N` runs waits in `RDKEY`, the next typed key MUST go to it. When there is none and the session does not wait, the program MUST stop as at a breakpoint.

#### Scenario: A key for the program
- **GIVEN** a program at `$0A00` that calls `RDKEY`
- **WHEN** the operator enters `G A00` and types `k`
- **THEN** the program returns with `$6B` in the accumulator

### Requirement: The firmware serves bank lines
Bank lines MUST be served by firmware code with no host request, and MUST NOT change registers or main memory (except `0/` deposits).

#### Scenario: A bank deposit leaves the rest alone
- **WHEN** the operator enters `1/2000: 48`
- **THEN** registers and main memory are unchanged
