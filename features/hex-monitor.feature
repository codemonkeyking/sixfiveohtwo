Feature: Hex monitor

  Scenario: A range dump shows consecutive bytes
    Given a reset processor
    And I poke $A9 into memory $0800
    And I poke $42 into memory $0801
    And I poke $85 into memory $0802
    And I poke $10 into memory $0803
    And I poke $A9 into memory $0804
    And I poke $00 into memory $0805
    And I poke $A5 into memory $0806
    And I poke $10 into memory $0807
    When I enter the monitor command "800.807"
    Then the monitor output is "$0800: A9 42 85 10 A9 00 A5 10"

  Scenario: Deposit pokes bytes without running them
    Given a reset processor
    When I enter the monitor command "800: A9 42"
    Then memory $0800 is $A9
    And memory $0801 is $42
    And the accumulator is $00
    And the cycle total is 0

  Scenario: Immediate LDA without dollar
    Given a reset processor
    When I enter the monitor command "800: LDA #01"
    Then memory $0800 is $A9
    And memory $0801 is $01
    And the monitor output is "$0800: A9 01\n$0802: "
    And the accumulator is $00
    And the cycle total is 0

  Scenario: Immediate LDA with dollar
    Given a reset processor
    When I enter the monitor command "800: LDA #$00"
    Then memory $0800 is $A9
    And memory $0801 is $00
    And the monitor output is "$0800: A9 00\n$0802: "

  Scenario: LDA #$42 opens the next address
    Given a reset processor
    When I enter the monitor command "800: LDA #$42"
    Then memory $0800 is $A9
    And memory $0801 is $42
    And the monitor output is "$0800: A9 42\n$0802: "

  Scenario: The next line assembles at the continued address
    Given a reset processor
    And the operator entered "800: LDA #$42"
    When I enter the monitor command "RTS"
    Then memory $0802 is $60
    And the monitor output is "$0802: 60\n$0803: "

  Scenario: Return with no payload
    Given a reset processor
    And the operator entered "800: LDA #$42"
    When the operator enters an empty line
    Then memory $0802 is $00
    And the monitor is at the * prompt

  Scenario: Mnemonic without an address
    Given a reset processor
    When I enter the monitor command "LDA #01"
    Then the monitor reports an error
    And memory $0800 is $00
    And the accumulator is $00

  Scenario: Unknown mnemonic
    Given a reset processor
    When I enter the monitor command "800: ZZZ"
    Then the monitor reports an error
    And memory $0800 is $00

  Scenario: Zero-page and absolute forms
    Given a reset processor
    And the operator entered "800: LDA 10"
    When I enter the monitor command "LDA 1234"
    Then memory $0800 is $A5
    And memory $0801 is $10
    And memory $0802 is $AD
    And memory $0803 is $34
    And memory $0804 is $12

  Scenario: Branch to an address
    Given a reset processor
    When I enter the monitor command "800: BNE 810"
    Then memory $0800 is $D0
    And memory $0801 is $0E

  Scenario: Branch out of range
    Given a reset processor
    When I enter the monitor command "800: BNE 900"
    Then the monitor reports an error
    And memory $0800 is $00

  Scenario: Bad continue closes line-entry
    Given a reset processor
    And the operator entered "800: LDA #$42"
    When I enter the monitor command "ZZZ"
    Then the monitor reports an error
    And memory $0802 is $00

  Scenario: Deposit wraps the address space
    Given a reset processor
    When I enter the monitor command "FFFF: AA BB"
    Then memory $FFFF is $00
    And memory $0000 is $BB

  Scenario: R prints processor state
    Given a reset processor
    When I enter the monitor command "R"
    Then the monitor output is "A=$00 N=0 Z=0 PC=$0000 CYC=0"

  Scenario: GO runs a deposited load until RTS
    Given a reset processor
    And I poke $A9 into memory $0800
    And I poke $42 into memory $0801
    And I poke $60 into memory $0802
    When I enter the monitor command "G 800"
    Then the accumulator is $42
    And the program counter is $0000
    And the monitor output is "A=$42 N=0 Z=0 PC=$0000 CYC=8"

  Scenario: GO runs a deposited absolute load until RTS
    Given a reset processor
    And I poke $42 into memory $2000
    And I poke $AD into memory $0800
    And I poke $00 into memory $0801
    And I poke $20 into memory $0802
    And I poke $60 into memory $0803
    When I enter the monitor command "G 800"
    Then the accumulator is $42
    And the program counter is $0000
    And the cycle total is 10

  Scenario: GO JSR then RTS then RTS
    Given a reset processor
    And I poke $A9 into memory $2000
    And I poke $42 into memory $2001
    And I poke $60 into memory $2002
    And I poke $20 into memory $0800
    And I poke $00 into memory $0801
    And I poke $20 into memory $0802
    And I poke $60 into memory $0803
    When I enter the monitor command "G 800"
    Then the accumulator is $42
    And the program counter is $0000

  Scenario: GO returns to the monitor on BRK
    Given a reset processor
    And I poke $A9 into memory $0800
    And I poke $42 into memory $0801
    And I poke $00 into memory $0802
    When I enter the monitor command "G 800"
    Then the accumulator is $42
    And the program counter is $0803
    And the cycle total is 9
    And the monitor reports "BRK stopped execution"

  Scenario: GO returns to the monitor on an unknown opcode
    Given a reset processor
    And I poke $A9 into memory $0800
    And I poke $42 into memory $0801
    And I poke $02 into memory $0802
    When I enter the monitor command "G 800"
    Then the accumulator is $42
    And the program counter is $0802
    And the cycle total is 2
    And the monitor reports "unimplemented opcode $02"

  Scenario: Save a short range
    Given a reset processor
    And a file workspace
    And I poke $A9 into memory $0800
    And I poke $42 into memory $0801
    When I save "800.801" to "image.bin"
    Then the file "image.bin" holds hex "00 08 A9 42"
    And the accumulator is $00
    And the cycle total is 0

  Scenario: Save wraps the address space
    Given a reset processor
    And a file workspace
    And I poke $AA into memory $FFFF
    And I poke $BB into memory $0000
    When I save "FFFF.0000" to "wrap.bin"
    Then the file "wrap.bin" holds hex "FF FF AA BB"

  Scenario: Load at the saved address
    Given a reset processor
    And a file workspace
    And I write hex "00 08 A9 42" to "image.bin"
    When I load the image "image.bin"
    Then memory $0800 is $A9
    And memory $0801 is $42
    And the monitor reports "$0800"
    And the accumulator is $00
    And the cycle total is 0

  Scenario: Load at an address
    Given a reset processor
    And a file workspace
    And I write hex "00 08 A9 42" to "image.bin"
    When I load "900" from "image.bin"
    Then memory $0900 is $A9
    And memory $0800 is $00

  Scenario: L of a file without a load address
    Given a reset processor
    And a file workspace
    And I write hex "A9 42" to "raw.bin"
    When I load the image "raw.bin"
    Then the monitor reports "not a load image"
    And memory $0800 is $00

  Scenario: Load wraps the address space
    Given a reset processor
    And a file workspace
    And I write hex "FF FF AA BB" to "wrap.bin"
    When I load the image "wrap.bin"
    Then the monitor reports "load writes firmware at $FFFF"

  Scenario: Load of a missing file
    Given a reset processor
    And a file workspace
    When I load "800" from "missing.bin"
    Then the monitor reports an error
    And memory $0800 is $00
    And the accumulator is $00

  Scenario: D lists one instruction
    Given a reset processor
    And I poke $A9 into memory $0800
    And I poke $42 into memory $0801
    When I enter the monitor command "D 800"
    Then the monitor output is "$0800: A9 42     LDA #$42"
    And the accumulator is $00
    And the cycle total is 0

  Scenario: D lists a range of instructions
    Given a reset processor
    And I poke $A9 into memory $0800
    And I poke $42 into memory $0801
    And I poke $60 into memory $0802
    When I enter the monitor command "D 800.802"
    Then the monitor output is "$0800: A9 42     LDA #$42\n$0802: 60        RTS"

  Scenario: A listing wraps the address space
    Given a reset processor
    And I poke $EA into memory $FFFF
    And I poke $60 into memory $0000
    When I enter the monitor command "D FFFF.0000"
    Then the monitor output is "$FFFF: EA        NOP\n$0000: 60        RTS"

  Scenario: D lists an unknown opcode as data
    Given a reset processor
    And I poke $A9 into memory $0800
    And I poke $42 into memory $0801
    And I poke $02 into memory $0802
    And I poke $60 into memory $0803
    When I enter the monitor command "D 800.803"
    Then the monitor output is "$0800: A9 42     LDA #$42\n$0802: 02        .BYTE $02\n$0803: 60        RTS"
    And the accumulator is $00

  Scenario: Incomplete D is rejected
    Given a reset processor
    When I enter the monitor command "D"
    Then the monitor reports an error
    And the accumulator is $00
    And the cycle total is 0

  Scenario: GO CMP then BEQ to RTS
    Given a reset processor
    And I poke $A9 into memory $0800
    And I poke $42 into memory $0801
    And I poke $C9 into memory $0802
    And I poke $42 into memory $0803
    And I poke $F0 into memory $0804
    And I poke $02 into memory $0805
    And I poke $A9 into memory $0806
    And I poke $00 into memory $0807
    And I poke $60 into memory $0808
    When I enter the monitor command "G 800"
    Then the accumulator is $42
    And the program counter is $0000
    And the cycle total is 13

  Scenario: GO BNE falls through to a second load
    Given a reset processor
    And I poke $A9 into memory $0800
    And I poke $42 into memory $0801
    And I poke $C9 into memory $0802
    And I poke $42 into memory $0803
    And I poke $D0 into memory $0804
    And I poke $02 into memory $0805
    And I poke $A9 into memory $0806
    And I poke $00 into memory $0807
    And I poke $60 into memory $0808
    When I enter the monitor command "G 800"
    Then the accumulator is $00
    And the program counter is $0000
    And the cycle total is 14

  Scenario: A assembles a file without running it
    Given a reset processor
    And a file workspace
    And I write text "* = $A000\n  LDA #$42\n  RTS\n" to "t.asm"
    When I enter "A" with the file "t.asm"
    Then the monitor reports "$A000"
    And memory $A000 is $A9
    And memory $A001 is $42
    And the monitor is at the * prompt

  Scenario: A failed assembly leaves memory unchanged
    Given a reset processor
    And a file workspace
    And I write text "* = $A000\n  NOP\n  LDQ #1\n" to "bad.asm"
    When I enter "A" with the file "bad.asm"
    Then the monitor reports "LDQ"
    And memory $A000 is $00

  Scenario: RUN assembles and runs a file
    Given a reset processor
    And a file workspace
    And I write text "* = $A000\n  LDA #$42\n  RTS\n" to "t.asm"
    When I enter "RUN" with the file "t.asm"
    Then the monitor reports "A=$42"
    And the monitor is at the * prompt

  Scenario: RUN returns on a fresh line in the monitor color
    Given a reset processor
    And a file workspace
    And I write text "* = $A000\n  LDA #$1E\n  STA $26\n  LDA #$48\n  JSR $FDED\n  LDA #$49\n  JSR $FDED\n  RTS\n" to "c.asm"
    When I enter "RUN" with the file "c.asm"
    Then the monitor reports "HI\nA="
    And memory $0026 is $70
    And the monitor is at the * prompt

  Scenario: BRK ends a frame in a RUN program
    Given a reset processor
    And a file workspace
    And I write text "* = $A000\nframe:\n  BRK\n  LDA $27\n  BEQ frame\n  RTS\n" to "f.asm"
    When I enter "RUN" with the file "f.asm"
    And I press "q"
    Then the monitor reports "A=$F1"
    And memory $0027 is $00
    And the monitor is at the * prompt

  Scenario: RUN serves RDKEY to the program
    Given a reset processor
    And a file workspace
    And I write text "* = $A000\n  JSR $FD0C\n  STA $A080\n  RTS\n" to "k.asm"
    When I enter "RUN" with the file "k.asm"
    And I press "x"
    Then memory $A080 is $78
    And the monitor is at the * prompt

  Scenario: RUN without a path is rejected
    Given a reset processor
    When I enter the monitor command "RUN"
    Then the monitor reports an error

  Scenario: Cursor after the prompt
    Given a reset processor
    And I poke $70 into memory $0026
    When the operator enters an empty line
    Then text bank $0BD2 is $07
    And text bank $0B82 is $00

  Scenario: CLS clears the screen and shows the registers
    Given a reset processor
    And I poke $1E into memory $0026
    And I poke $01 into memory $0028
    When I enter the monitor command "CLS"
    Then editor row 0 is "A=$00 N=0 Z=0 PC=$0000 CYC=0"
    And editor row 1 is "*"
    And editor row 2 is ""
    And text bank $0B80 is $70
    And text bank $0BD0 is $70
    And memory $0026 is $70
    And memory $0028 is $00
    And the accumulator is $00

  Scenario: C alone is still an address
    Given a reset processor
    And I poke $5A into memory $000C
    When I enter the monitor command "C"
    Then the monitor output is "$000C: 5A"

  Scenario: A program store into ROM is ignored
    Given a reset processor
    And I poke $A9 into memory $A000
    And I poke $00 into memory $A001
    And I poke $8D into memory $A002
    And I poke $00 into memory $A003
    And I poke $F0 into memory $A004
    And I poke $8D into memory $A005
    And I poke $FF into memory $A006
    And I poke $CF into memory $A007
    And I poke $60 into memory $A008
    And I poke $99 into memory $CFFF
    When I enter the monitor command "G A000"
    Then memory $F000 is $A5
    And memory $CFFF is $00

  Scenario: Load into the I/O page is refused
    Given a reset processor
    And a file workspace
    And I write hex "00 00 11 22" to "two.bin"
    When I load "CFFF" from "two.bin"
    Then the monitor reports "load writes firmware at $D000"
    And memory $CFFF is $00

  Scenario: Dump the text bank
    Given a reset processor
    And I poke $48 into text bank $2000
    And I poke $49 into text bank $2001
    When I enter the monitor command "1/2000.2001"
    Then the monitor output is "1/2000: 48 49"

  Scenario: Examine one byte of hires page 1
    Given a reset processor
    And I poke $5A into bank 2 offset $0010
    When I enter the monitor command "2/10"
    Then the monitor output is "2/0010: 5A"

  Scenario: Deposit into hires page 2
    Given a reset processor
    When I enter the monitor command "3/0: 0F"
    Then bank 3 offset $0000 is $0F
    And memory $0000 is $00

  Scenario: BCOPY copies hires page 2 over page 1
    Given a reset processor
    And I poke $11 into bank 3 offset $0000
    And I poke $22 into bank 2 offset $0000
    When I enter the monitor command "800: A9 03 8D 70 D0 20 F0 FF 60"
    And I enter the monitor command "800G"
    Then bank 2 offset $0000 is $11
    And bank 3 offset $0000 is $11

  Scenario: HCHAR draws a glyph on the hires page
    Given a reset processor
    When I enter the monitor command "800: A9 07 85 1B A9 00 85 12 85 13 85 1D A9 41 A0 00 20 F3 FF 60"
    And I enter the monitor command "800G"
    Then bank 2 offset $0000 is $00
    And bank 2 offset $0002 is $07
    And bank 2 offset $0141 is $07

  Scenario: Bank 0 is main memory
    Given a reset processor
    And I poke $A9 into memory $0800
    When I enter the monitor command "0/800"
    Then the monitor output is "0/0800: A9"

  Scenario: A bad bank is rejected
    Given a reset processor
    When I enter the monitor command "4/400"
    Then the monitor reports an error

  Scenario: RUN calls kernal WAIT and keeps X, Y, and memory
    Given a reset processor
    And a file workspace
    And I write text "* = $A000\n  LDX #$12\n  LDY #$34\n  LDA #$01\n  JSR $FCA8\n  STA $A080\n  STX $A081\n  STY $A082\n  RTS\n" to "w.asm"
    When I enter "RUN" with the file "w.asm"
    Then memory $A080 is $00
    And memory $A081 is $12
    And memory $A082 is $34
    And the monitor is at the * prompt
