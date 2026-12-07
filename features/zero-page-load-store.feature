Feature: Zero-page load and store

  Scenario: A stored value can be loaded back
    Given a reset processor
    When I execute the hex bytes "A9 42 85 10 A9 00 A5 10"
    Then the accumulator is $42
    And memory $0010 is $42
    And the cycle total is 10
