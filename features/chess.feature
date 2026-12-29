Feature: Chess against the machine (examples/bin/chess.c)

  # Each frame takes one queued key, and the shell host stops the program at a
  # frame when no key is waiting. Space has the machine move at once.
  # crates/examples/tests/all/chess.rs has the tests of the hires board, and
  # examples/test/chess_test.c those of the rules and of the opponent.

  Background:
    Given a reset processor
    And a file workspace
    And the root has the C tools
    And the root has the file "bin/chess.c" from "examples/bin/chess.c"
    And the root has the file "lib/chess/game.h" from "examples/lib/chess/game.h"
    And the root has the file "lib/chess/pieces.h" from "examples/lib/chess/pieces.h"
    And the root has the file "lib/chess/moves.asm" from "examples/lib/chess/moves.asm"
    And the root has the file "lib/chess/search.asm" from "examples/lib/chess/search.asm"

  Scenario: The text board
    When I enter the shell command "chess -t"
    Then screen row 0 contains "CHESS"
    And screen row 2 contains "8  r   n   b   q   k   b   n   r"
    And screen row 4 contains "7  p   p   p   p   p   p   p   p"
    And screen row 16 contains "1  R   N   B   Q   K   B   N   R"
    And screen row 18 contains "a   b   c   d   e   f   g   h"
    And screen row 2 contains "LEVEL 2"
    And screen row 4 contains ">WHITE"
    And screen row 8 contains "YOUR MOVE"
    And screen row 19 contains "Undo   Level"

  Scenario: Another argument
    Given the root has the sample program "echo"
    When I enter the shell command "chess -x"
    Then the shell shows "chess: -x"
    And the shell shows "usage: chess [-t]"
    When I enter the shell command "chess -x || echo failed $?"
    Then the shell shows "failed 1"

  Scenario: A move, and the answer of the machine
    When I enter the shell command "chess -t"
    And I press "e2e4\r"
    Then screen row 10 contains "1. e2e4"
    And screen row 5 contains ">BLACK"
    And screen row 8 contains "THINKING"
    When I press " "
    Then screen row 4 contains ">WHITE"
    And screen row 8 contains "YOUR MOVE"
    When I press "u\r"
    Then screen row 14 contains "2  P   P   P   P   P   P   P   P"
    And screen row 4 contains "7  p   p   p   p   p   p   p   p"

  Scenario: Lines that are no moves
    When I enter the shell command "chess -t"
    And I press "e2e5\r"
    Then screen row 23 contains "No: e2e5"
    And screen row 8 contains "YOUR MOVE"
    When I press "hello\r"
    Then screen row 23 contains "No: hello"
    When I press "e2e5\b4"
    Then screen row 21 contains "Move: e2e4_"
    When I press "\r"
    Then screen row 10 contains "1. e2e4"

  Scenario: The other side
    When I enter the shell command "chess -t"
    And I press "s\r"
    Then screen row 2 contains "1  R   N   B   K   Q   B   N   R"
    And screen row 18 contains "h   g   f   e   d   c   b   a"
    And screen row 8 contains "THINKING"
    When I press " "
    Then screen row 10 contains "1. "
    And screen row 5 contains ">BLACK"

  Scenario: Levels
    When I enter the shell command "chess -t"
    And I press "l5\r"
    Then screen row 2 contains "LEVEL 5"
    When I press "l\r"
    Then screen row 23 contains "Level, 1 to 6?"
    When I press "1"
    Then screen row 2 contains "LEVEL 1"
    When I press "l\r"
    And I press "7"
    Then screen row 2 contains "LEVEL 1"

  Scenario: A new game asks first
    When I enter the shell command "chess -t"
    And I press "e2e4\r"
    And I press " "
    And I press "n\r"
    Then screen row 23 contains "New game? Y/N"
    When I press "n"
    Then screen row 10 contains "1. e2e4"
    When I press "n\r"
    And I press "y"
    Then screen row 14 contains "2  P   P   P   P   P   P   P   P"

  Scenario: q quits to the shell
    When I enter the shell command "chess -t"
    And I press "q\r"
    Then the shell prompt is "/$ "
    When I enter the shell command "chess -t"
    And I press "e2e4\r"
    And I press "q"
    Then the shell prompt is "/$ "
