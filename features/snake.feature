Feature: Snake in C (examples/bin/snake.c)

  # The shell host stops a running program at a frame (BRK) when no key is
  # waiting, and each frame takes one queued key. A tick has two frames,
  # one that shows the move and one after the wait that takes a key. So one
  # "I press" of a single key is one step that sees the key, and in a long
  # string of keys each pair is one step.

  Background:
    Given a reset processor
    And a file workspace
    And the root has the C tools
    And the root has the file "bin/snake.c" from "examples/bin/snake.c"

  Scenario: The opening screen
    When I enter the shell command "snake"
    Then screen row 0 is "SCORE 0"
    And text bank $0450 is $23
    And text bank $07E8 is $40
    And text bank $07E7 is $6F
    And text bank $07E6 is $6F
    And text bank $07E5 is $20

  Scenario: The first key starts the game without moving the snake
    When I enter the shell command "snake"
    And I press " "
    Then text bank $07E8 is $40
    And text bank $05E3 is $2A

  Scenario: Each tick moves the snake one cell right
    When I enter the shell command "snake"
    And I press " "
    And I press " "
    Then text bank $07E9 is $40
    And text bank $07E8 is $6F
    And text bank $07E7 is $6F
    And text bank $07E6 is $20

  Scenario: A turn key steers the snake
    When I enter the shell command "snake"
    And I press " "
    And I press "w"
    Then text bank $0798 is $40

  Scenario: Reversing is ignored
    When I enter the shell command "snake"
    And I press " "
    And I press "a"
    Then text bank $07E9 is $40

  Scenario: Eating food scores and grows the snake
    When I enter the shell command "snake"
    And I press "w"
    And I press "            a                                                                         "
    Then screen row 0 is "SCORE 1"
    And text bank $05E3 is $40
    And text bank $05E4 is $6F
    And text bank $05E5 is $6F
    And text bank $05E6 is $6F
    And text bank $05E7 is $20

  Scenario: Hitting the wall ends the game and Return plays again
    When I enter the shell command "snake"
    And I press " "
    And I press "                                                                                "
    Then screen row 0 is "SCORE 0  GAME OVER"
    When I press "\r"
    Then screen row 0 is "SCORE 0"
    And text bank $07E8 is $40

  Scenario: q quits to the shell
    When I enter the shell command "snake"
    And I press " "
    And I press "q"
    Then the shell prompt is "/$ "
    And memory $0027 is $00
