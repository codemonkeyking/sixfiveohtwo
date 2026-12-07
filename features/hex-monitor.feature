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
    And I poke $EA into memory $0802
    When I enter the monitor command "G 800"
    Then the accumulator is $42
    And the program counter is $0802
    And the cycle total is 2
    And the monitor reports "unimplemented opcode $EA"
