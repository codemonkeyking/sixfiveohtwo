Feature: Hex monitor

  Scenario: A range dump shows consecutive bytes
    Given a reset processor
    And I poke $A9 into memory $0A00
    And I poke $42 into memory $0A01
    And I poke $85 into memory $0A02
    And I poke $10 into memory $0A03
    And I poke $A9 into memory $0A04
    And I poke $00 into memory $0A05
    And I poke $A5 into memory $0A06
    And I poke $10 into memory $0A07
    When I enter the monitor command "A00.A07"
    Then the monitor output is "$0A00: A9 42 85 10 A9 00 A5 10"

  Scenario: Deposit pokes bytes without running them
    Given a reset processor
    When I enter the monitor command "A00: A9 42"
    Then memory $0A00 is $A9
    And memory $0A01 is $42
    And the accumulator is $00
    And the cycle total is 0

  Scenario: Immediate LDA without dollar
    Given a reset processor
    When I enter the monitor command "A00: LDA #01"
    Then memory $0A00 is $A9
    And memory $0A01 is $01
    And the monitor output is "$0A00: A9 01\n$0A02: "
    And the accumulator is $00
    And the cycle total is 0

  Scenario: Immediate LDA with dollar
    Given a reset processor
    When I enter the monitor command "A00: LDA #$00"
    Then memory $0A00 is $A9
    And memory $0A01 is $00
    And the monitor output is "$0A00: A9 00\n$0A02: "

  Scenario: LDA #$42 opens the next address
    Given a reset processor
    When I enter the monitor command "A00: LDA #$42"
    Then memory $0A00 is $A9
    And memory $0A01 is $42
    And the monitor output is "$0A00: A9 42\n$0A02: "

  Scenario: The next line assembles at the continued address
    Given a reset processor
    And the operator entered "A00: LDA #$42"
    When I enter the monitor command "RTS"
    Then memory $0A02 is $60
    And the monitor output is "$0A02: 60\n$0A03: "

  Scenario: Return with no payload
    Given a reset processor
    And the operator entered "A00: LDA #$42"
    When the operator enters an empty line
    Then memory $0A02 is $00
    And the monitor is at the * prompt

  Scenario: Mnemonic without an address
    Given a reset processor
    When I enter the monitor command "LDA #01"
    Then the monitor reports an error
    And memory $0A00 is $00
    And the accumulator is $00

  Scenario: Unknown mnemonic
    Given a reset processor
    When I enter the monitor command "A00: ZZZ"
    Then the monitor reports an error
    And memory $0A00 is $00

  Scenario: Zero-page and absolute forms
    Given a reset processor
    And the operator entered "A00: LDA 10"
    When I enter the monitor command "LDA 1234"
    Then memory $0A00 is $A5
    And memory $0A01 is $10
    And memory $0A02 is $AD
    And memory $0A03 is $34
    And memory $0A04 is $12

  Scenario: Branch to an address
    Given a reset processor
    When I enter the monitor command "A00: BNE A10"
    Then memory $0A00 is $D0
    And memory $0A01 is $0E

  Scenario: Branch out of range
    Given a reset processor
    When I enter the monitor command "A00: BNE B00"
    Then the monitor reports an error
    And memory $0A00 is $00

  Scenario: Bad continue closes line-entry
    Given a reset processor
    And the operator entered "A00: LDA #$42"
    When I enter the monitor command "ZZZ"
    Then the monitor reports an error
    And memory $0A02 is $00

  Scenario: Deposit wraps the address space
    Given a reset processor
    When I enter the monitor command "FFFF: AA BB"
    Then memory $FFFF is $EF
    And memory $0000 is $BB

  Scenario: R prints processor state
    Given a reset processor
    When I enter the monitor command "R"
    Then the monitor output is "A=$00 N=0 Z=0 PC=$0000 CYC=0"

  Scenario: GO runs a deposited load until RTS
    Given a reset processor
    And I poke $A9 into memory $0A00
    And I poke $42 into memory $0A01
    And I poke $60 into memory $0A02
    When I enter the monitor command "G A00"
    Then the accumulator is $42
    And the program counter is $0000
    And the monitor output is "A=$42 N=0 Z=0 PC=$0000 CYC=8"

  Scenario: GO runs a deposited absolute load until RTS
    Given a reset processor
    And I poke $42 into memory $2000
    And I poke $AD into memory $0A00
    And I poke $00 into memory $0A01
    And I poke $20 into memory $0A02
    And I poke $60 into memory $0A03
    When I enter the monitor command "G A00"
    Then the accumulator is $42
    And the program counter is $0000
    And the cycle total is 10

  Scenario: GO JSR then RTS then RTS
    Given a reset processor
    And I poke $A9 into memory $2000
    And I poke $42 into memory $2001
    And I poke $60 into memory $2002
    And I poke $20 into memory $0A00
    And I poke $00 into memory $0A01
    And I poke $20 into memory $0A02
    And I poke $60 into memory $0A03
    When I enter the monitor command "G A00"
    Then the accumulator is $42
    And the program counter is $0000

  Scenario: GO returns to the monitor on BRK
    Given a reset processor
    And I poke $A9 into memory $0A00
    And I poke $42 into memory $0A01
    And I poke $00 into memory $0A02
    When I enter the monitor command "G A00"
    Then the accumulator is $42
    And the program counter is $0A03
    And the cycle total is 9
    And the monitor reports "BRK stopped execution"

  Scenario: GO returns to the monitor on an unknown opcode
    Given a reset processor
    And I poke $A9 into memory $0A00
    And I poke $42 into memory $0A01
    And I poke $02 into memory $0A02
    When I enter the monitor command "G A00"
    Then the accumulator is $42
    And the program counter is $0A02
    And the cycle total is 2
    And the monitor reports "unimplemented opcode $02"

  Scenario Outline: The former file commands are rejected
    Given a reset processor
    When I enter the monitor command "<command>"
    Then the monitor reports "invalid command: <command>"
    And memory $A000 is $00

    Examples:
      | command       |
      | A t.asm       |
      | RUN t.asm     |
      | L image.bin   |
      | S 800.801 out |

  Scenario: D lists one instruction
    Given a reset processor
    And I poke $A9 into memory $0A00
    And I poke $42 into memory $0A01
    When I enter the monitor command "D A00"
    Then the monitor output is "$0A00: A9 42     LDA #$42"
    And the accumulator is $00
    And the cycle total is 0

  Scenario: D lists a range of instructions
    Given a reset processor
    And I poke $A9 into memory $0A00
    And I poke $42 into memory $0A01
    And I poke $60 into memory $0A02
    When I enter the monitor command "D A00.A02"
    Then the monitor output is "$0A00: A9 42     LDA #$42\n$0A02: 60        RTS"

  Scenario: A listing wraps the address space
    Given a reset processor
    And I poke $EA into memory $FFFF
    And I poke $60 into memory $0000
    When I enter the monitor command "D FFFF.0000"
    Then the monitor output is "$FFFF: EA        NOP\n$0000: 60        RTS"

  Scenario: D lists an unknown opcode as data
    Given a reset processor
    And I poke $A9 into memory $0A00
    And I poke $42 into memory $0A01
    And I poke $02 into memory $0A02
    And I poke $60 into memory $0A03
    When I enter the monitor command "D A00.A03"
    Then the monitor output is "$0A00: A9 42     LDA #$42\n$0A02: 02        .BYTE $02\n$0A03: 60        RTS"
    And the accumulator is $00

  Scenario: Incomplete D is rejected
    Given a reset processor
    When I enter the monitor command "D"
    Then the monitor reports an error
    And the accumulator is $00
    And the cycle total is 0

  Scenario: GO CMP then BEQ to RTS
    Given a reset processor
    And I poke $A9 into memory $0A00
    And I poke $42 into memory $0A01
    And I poke $C9 into memory $0A02
    And I poke $42 into memory $0A03
    And I poke $F0 into memory $0A04
    And I poke $02 into memory $0A05
    And I poke $A9 into memory $0A06
    And I poke $00 into memory $0A07
    And I poke $60 into memory $0A08
    When I enter the monitor command "G A00"
    Then the accumulator is $42
    And the program counter is $0000
    And the cycle total is 13

  Scenario: GO BNE falls through to a second load
    Given a reset processor
    And I poke $A9 into memory $0A00
    And I poke $42 into memory $0A01
    And I poke $C9 into memory $0A02
    And I poke $42 into memory $0A03
    And I poke $D0 into memory $0A04
    And I poke $02 into memory $0A05
    And I poke $A9 into memory $0A06
    And I poke $00 into memory $0A07
    And I poke $60 into memory $0A08
    When I enter the monitor command "G A00"
    Then the accumulator is $00
    And the program counter is $0000
    And the cycle total is 14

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
    When I enter the monitor command "A00: A9 03 8D 70 08 20 F0 FF 60"
    And I enter the monitor command "A00G"
    Then bank 2 offset $0000 is $11
    And bank 3 offset $0000 is $11

  Scenario: HCHAR draws a glyph on the hires page
    Given a reset processor
    When I enter the monitor command "A00: A9 07 85 1B A9 00 85 12 85 13 85 1D A9 41 A0 00 20 F3 FF 60"
    And I enter the monitor command "A00G"
    Then bank 2 offset $0000 is $00
    And bank 2 offset $0002 is $07
    And bank 2 offset $0141 is $07

  Scenario: Bank 0 is main memory
    Given a reset processor
    And I poke $A9 into memory $0A00
    When I enter the monitor command "0/A00"
    Then the monitor output is "0/0A00: A9"

  Scenario: A bad bank is rejected
    Given a reset processor
    When I enter the monitor command "4/400"
    Then the monitor reports an error

  Scenario: GO calls kernal WAIT and keeps X, Y, and memory
    Given a reset processor
    When I enter the monitor command "A000: A2 12 A0 34 A9 01 20 A8 FC 8D 80 A0 8E 81 A0 8C 82 A0 60"
    And I enter the monitor command "A000G"
    Then memory $A080 is $00
    And memory $A081 is $12
    And memory $A082 is $34
    And the monitor is at the * prompt
