Feature: Jump

  Scenario: JMP to a load then RTS
    Given a reset processor
    And I poke $A9 into memory $2000
    And I poke $42 into memory $2001
    And I poke $60 into memory $2002
    And I poke $4C into memory $0800
    And I poke $00 into memory $0801
    And I poke $20 into memory $0802
    When I enter the monitor command "G 800"
    Then the accumulator is $42
    And the program counter is $0000
