Feature: NMOS decimal mode

  SED switches ADC and SBC to packed BCD. A and carry are decimal-corrected.
  The flags follow the NMOS 6502: Z comes from the binary sum, N and V from the
  intermediate result, and SBC keeps every flag binary.

  Scenario: ADC carries a decimal digit
    Given a reset processor
    When I execute the hex bytes "F8 18 A9 09 69 01"
    Then the accumulator is $10
    And the carry flag is clear
    And the decimal flag is set
    And the cycle total is 8

  Scenario: ADC wraps $99 to $00 with carry
    Given a reset processor
    When I execute the hex bytes "F8 18 A9 99 69 01"
    Then the accumulator is $00
    And the carry flag is set
    And the zero flag is clear
    And the negative flag is set

  Scenario: ADC adds a zero-page byte and the incoming carry
    Given a reset processor
    And I poke $46 into memory $0010
    When I execute the hex bytes "F8 38 A9 58 65 10"
    Then the accumulator is $05
    And the carry flag is set
    And the overflow flag is set

  Scenario: SBC borrows a decimal digit
    Given a reset processor
    When I execute the hex bytes "F8 38 A9 40 E9 13"
    Then the accumulator is $27
    And the carry flag is set

  Scenario: SBC wraps $00 to $99 with borrow
    Given a reset processor
    When I execute the hex bytes "F8 38 A9 00 E9 01"
    Then the accumulator is $99
    And the carry flag is clear
    And the negative flag is set

  Scenario: CLD restores binary ADC
    Given a reset processor
    When I execute the hex bytes "F8 D8 18 A9 09 69 01"
    Then the accumulator is $0A
    And the decimal flag is clear
