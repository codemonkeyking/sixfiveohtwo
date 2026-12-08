Feature: Indexed load and store

  Scenario: LDA zp,X walks a zero-page table
    Given a reset processor
    And I poke $41 into memory $0010
    And I poke $42 into memory $0011
    When I execute the hex bytes "A2 00 B5 10 A2 01 B5 10"
    Then the accumulator is $42
    And X is $01
    And the cycle total is 12
