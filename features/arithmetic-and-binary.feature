Feature: Arithmetic and binary instructions

  Scenario: AND zp,X walks a zero-page table
    Given a reset processor
    And I poke $0F into memory $0010
    And I poke $F0 into memory $0011
    When I execute the hex bytes "A9 FF A2 00 35 10 A9 FF A2 01 35 10"
    Then the accumulator is $F0
    And X is $01
    And the cycle total is 16

  Scenario: ASL rewrites a zero-page byte
    Given a reset processor
    And I poke $40 into memory $0010
    When I execute the hex bytes "06 10"
    Then memory $0010 is $80
    And the cycle total is 5

  Scenario: INX wraps from $FF to $00
    Given a reset processor
    When I execute the hex bytes "A2 FF E8"
    Then X is $00
    And the cycle total is 4
