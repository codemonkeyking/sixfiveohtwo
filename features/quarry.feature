Feature: A game of falling blocks in C (examples/bin/quarry.c)

  # Each frame takes one queued key, and the shell host stops the program at a
  # frame when no key is waiting. crates/examples/tests/all/quarry.rs has the
  # tests by time and sound, and examples/test/quarry_test.c those of the rules.

  Background:
    Given a reset processor
    And a file workspace
    And the root has the C tools
    And the root has the file "bin/quarry.c" from "examples/bin/quarry.c"

  Scenario: The opening screen
    When I enter the shell command "quarry"
    Then screen row 4 contains "SCORE 0"
    And screen row 5 contains "LEVEL 1"
    And screen row 6 contains "ROWS 0"
    And text bank $053C is $20

  Scenario: P pauses, and any key goes on
    When I enter the shell command "quarry"
    And I press " p"
    Then screen row 23 contains "PAUSED"
    When I press " "
    Then screen row 4 contains "SCORE 0"

  Scenario: A best score with a name stays in the file
    When I enter the shell command "quarry"
    And I press "                                        "
    Then screen row 23 contains "GAME OVER"
    When I press "                                        "
    And I press "ada\r"
    Then screen row 10 contains "1 ada"
    When I press "\r"
    And I press "q"
    Then the shell prompt is "/$ "
    When I enter the shell command "quarry"
    Then screen row 10 contains "1 ada"

  Scenario: q quits to the shell
    When I enter the shell command "quarry"
    And I press " "
    And I press "q"
    Then the shell prompt is "/$ "
    And memory $0027 is $00
