Feature: A game of cities and discoveries (examples/bin/ages.c)

  # What it says before it has a page, and how it leaves. crates/examples/tests/all/ages.rs
  # has the tests of the page and of the saved game, and examples/test/ages_*_test.c
  # those of the map, of the rules and of the people that the machine leads.

  Background:
    Given a reset processor
    And a file workspace
    And the root has the C tools
    And the root has the sample program "echo"
    And the root has the file "bin/ages.c" from "examples/bin/ages.c"
    And the root has the file "lib/ages/land.h" from "examples/lib/ages/land.h"
    And the root has the file "lib/ages/fast.asm" from "examples/lib/ages/fast.asm"
    And the root has the file "lib/ages/draw.asm" from "examples/lib/ages/draw.asm"
    And the root has the file "lib/ages/fields.asm" from "examples/lib/ages/fields.asm"
    And the root has the file "lib/ages/tables.h" from "examples/lib/ages/tables.h"
    And the root has the file "lib/ages/rules.h" from "examples/lib/ages/rules.h"
    And the root has the file "lib/ages/minds.h" from "examples/lib/ages/minds.h"
    And the root has the file "lib/ages/way.asm" from "examples/lib/ages/way.asm"
    And the root has the file "lib/ages/words" from "examples/lib/ages/words"
    And the root has the file "lib/ages/names" from "examples/lib/ages/names"
    And the root has the file "lib/ages/names.h" from "examples/lib/ages/names.h"

  Scenario: Another argument
    When I enter the shell command "ages -x || echo failed $?"
    Then the shell shows "-x"
    And the shell shows "usage: ages"
    And the shell shows "failed 1"

  Scenario: Without its pictures
    When I enter the shell command "ages || echo failed $?"
    Then the shell shows "ages: cannot read /lib/ages/pictures"
    And the shell shows "failed 1"

  Scenario: The first page, the keys, and back to the shell without saving
    Given the root has the file "lib/ages/pictures" from "examples/lib/ages/pictures"
    When I enter the shell command "ages"
    Then bank 2 has pixels of color 162 in rows 160 to 167
    When I press "?"
    Then bank 2 has pixels of color 162 in rows 8 to 15
    When I press " :q!\r"
    And I enter the shell command "echo back"
    Then the shell shows "back"

  Scenario: The status after leaving
    Given the root has the file "lib/ages/pictures" from "examples/lib/ages/pictures"
    When I enter the shell command "ages && echo status $?"
    And I press "B:q!\r"
    Then the shell shows "status 0"
