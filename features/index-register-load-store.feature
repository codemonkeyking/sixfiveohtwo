Feature: Index register load and store

  Scenario: A stored X can be loaded back
    Given a reset processor
    When I execute the hex bytes "A2 42 86 10 A2 00 A6 10"
    Then X is $42
    And memory $0010 is $42
    And the cycle total is 10
