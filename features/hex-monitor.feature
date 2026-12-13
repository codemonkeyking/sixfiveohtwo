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

  Scenario: Bad continue closes line-entry
    Given a reset processor
    And the operator entered "800: LDA #$42"
    When I enter the monitor command "ZZZ"
    Then the monitor reports an error
    And memory $0802 is $00

  Scenario: Deposit wraps the address space
    Given a reset processor
    When I enter the monitor command "FFFF: AA BB"
    Then memory $FFFF is $AA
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
    Then the file "image.bin" holds hex "A9 42"
    And the accumulator is $00
    And the cycle total is 0

  Scenario: Save wraps the address space
    Given a reset processor
    And a file workspace
    And I poke $AA into memory $FFFF
    And I poke $BB into memory $0000
    When I save "FFFF.0000" to "wrap.bin"
    Then the file "wrap.bin" holds hex "AA BB"

  Scenario: Load at an address
    Given a reset processor
    And a file workspace
    And I write hex "A9 42" to "image.bin"
    When I load "800" from "image.bin"
    Then memory $0800 is $A9
    And memory $0801 is $42
    And the accumulator is $00
    And the cycle total is 0

  Scenario: Load wraps the address space
    Given a reset processor
    And a file workspace
    And I write hex "AA BB" to "wrap.bin"
    When I load "FFFF" from "wrap.bin"
    Then memory $FFFF is $AA
    And memory $0000 is $BB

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
    And I write text "* = $0C00\n  LDA #$42\n  RTS\n" to "t.asm"
    When I enter "A" with the file "t.asm"
    Then the monitor reports "$0C00"
    And memory $0C00 is $A9
    And memory $0C01 is $42
    And the monitor is at the * prompt

  Scenario: A failed assembly leaves memory unchanged
    Given a reset processor
    And a file workspace
    And I write text "* = $0C00\n  NOP\n  LDQ #1\n" to "bad.asm"
    When I enter "A" with the file "bad.asm"
    Then the monitor reports "LDQ"
    And memory $0C00 is $00

  Scenario: RUN assembles and runs a file
    Given a reset processor
    And a file workspace
    And I write text "* = $0C00\n  LDA #$42\n  RTS\n" to "t.asm"
    When I enter "RUN" with the file "t.asm"
    Then the monitor reports "A=$42"
    And the monitor is at the * prompt

  Scenario: RUN returns on a fresh line in the monitor color
    Given a reset processor
    And a file workspace
    And I write text "* = $0C00\n  LDA #$1E\n  STA $26\n  LDA #$48\n  JSR $FDED\n  LDA #$49\n  JSR $FDED\n  RTS\n" to "c.asm"
    When I enter "RUN" with the file "c.asm"
    Then the monitor reports "HI\nA="
    And memory $0026 is $70
    And the monitor is at the * prompt

  Scenario: BRK ends a frame in a RUN program
    Given a reset processor
    And a file workspace
    And I write text "* = $0C00\nframe:\n  BRK\n  LDA $27\n  BEQ frame\n  RTS\n" to "f.asm"
    When I enter "RUN" with the file "f.asm"
    And I press "q"
    Then the monitor reports "A=$F1"
    And memory $0027 is $00
    And the monitor is at the * prompt

  Scenario: RUN serves RDKEY to the program
    Given a reset processor
    And a file workspace
    And I write text "* = $0C00\n  JSR $FD0C\n  STA $0C80\n  RTS\n" to "k.asm"
    When I enter "RUN" with the file "k.asm"
    And I press "x"
    Then memory $0C80 is $78
    And the monitor is at the * prompt

  Scenario: RUN without a path is rejected
    Given a reset processor
    When I enter the monitor command "RUN"
    Then the monitor reports an error

  Scenario: Cursor after the prompt
    Given a reset processor
    And I poke $70 into memory $0026
    When the operator enters an empty line
    Then memory $D852 is $07
    And memory $D802 is $00
