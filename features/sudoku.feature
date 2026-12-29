Feature: Sudoku with a solver that reasons (examples/bin/sudoku.c)

  # What it says before it has a page. crates/examples/tests/all/sudoku.rs has the
  # tests of the page, and examples/test/sudoku_test.c those of the solver, of the
  # puzzles and of the hints. The shell host stops a program at a frame when no key is
  # waiting, and the search for solutions has a frame at each guess, for Esc.

  Background:
    Given a reset processor
    And a file workspace
    And the root has the C tools
    And the root has the sample program "echo"
    And the root has the file "bin/sudoku.c" from "examples/bin/sudoku.c"
    And the root has the file "lib/sudoku/solver.h" from "examples/lib/sudoku/solver.h"
    And the root has the file "lib/sudoku/solver.asm" from "examples/lib/sudoku/solver.asm"
    And the root has the file "lib/sudoku/maker.h" from "examples/lib/sudoku/maker.h"
    And the root has the file "lib/sudoku/game.h" from "examples/lib/sudoku/game.h"
    And the root has the file "lib/sudoku/game.asm" from "examples/lib/sudoku/game.asm"

  Scenario: Another argument
    When I enter the shell command "sudoku -x || echo failed $?"
    Then the shell shows "sudoku: -x"
    And the shell shows "usage: sudoku [file]"
    And the shell shows "failed 1"
    When I enter the shell command "sudoku a b || echo failed $?"
    Then the shell shows "usage: sudoku [file]"

  Scenario: A puzzle from a file, and back to the shell
    When I write the file "p":
      """
      5.. 8.6 ...
      ... ... 2.7
      ..1 ... ..3

      ... 6.. .19
      .5. .3. .7.
      84. ..7 ...

      9.. ... 4..
      7.8 ... ...
      000 3.9 ..2
      """
    And I enter the shell command "sudoku p && echo status $?"
    And I press "q"
    Then the shell shows "status 0"

  Scenario: No such file
    When I enter the shell command "sudoku nothing || echo failed $?"
    Then the shell shows "sudoku: nothing: cannot open"
    And the shell shows "failed 1"

  Scenario: Too few cells and too many
    When I write the file "short":
      """
      5..8.6.........2.7..1.....3...6...19.5..3..7.84...7...9.....4..7.8.........3.9..
      """
    And I enter the shell command "sudoku short || echo failed $?"
    Then the shell shows "sudoku: short: 80 cells, not 81"
    And the shell shows "failed 1"
    When I write the file "long":
      """
      5..8.6.........2.7..1.....3...6...19.5..3..7.84...7...9.....4..7.8.........3.9..2.
      """
    And I enter the shell command "sudoku long"
    Then the shell shows "sudoku: long: 82 cells, not 81"

  Scenario: Another character
    When I write the file "x":
      """
      5..8x6.........2.7..1.....3...6...19.5..3..7.84...7...9.....4..7.8.........3.9..2
      """
    And I enter the shell command "sudoku x || echo failed $?"
    Then the shell shows "sudoku: x: x is no cell"
    And the shell shows "failed 1"

  Scenario: Puzzles without exactly one solution
    When I write the file "none":
      """
      5..8.6.........2.7..1.....3...6...19.5..3..7.84...7...9.....4..7.8.........3.9..1
      """
    And I enter the shell command "sudoku none || echo failed $?"
    And I press "          "
    Then the shell shows "sudoku: none: no solution"
    And the shell shows "failed 1"
    When I write the file "twice":
      """
      55.8.6.........2.7..1.....3...6...19.5..3..7.84...7...9.....4..7.8.........3.9..2
      """
    And I enter the shell command "sudoku twice"
    Then the shell shows "sudoku: twice: no solution"
    When I write the file "two":
      """
      5..8.6.........2.7..1.....3...6...19.5..3..7.84...7...9.....4..7.8.........3.9..5
      """
    And I enter the shell command "sudoku two || echo failed $?"
    And I press "          "
    Then the shell shows "sudoku: two: more than one solution"
    And the shell shows "failed 1"

  Scenario: Too few digits for one solution
    When I write the file "few":
      """
      5..8.6.........2.7..1.....3...6...19.5..3........................................
      """
    And I enter the shell command "sudoku few || echo failed $?"
    Then the shell shows "sudoku: few: 12 digits, fewer than 17"
    And the shell shows "failed 1"
