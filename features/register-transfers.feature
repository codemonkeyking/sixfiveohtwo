Feature: Register transfers

  Scenario: TAX then TXA copies A through X
    Given a reset processor
    When I execute the hex bytes "A9 42 AA 8A"
    Then the accumulator is $42
    And X is $42
    And the cycle total is 6
