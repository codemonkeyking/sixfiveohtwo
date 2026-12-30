Feature: A game of nations against the machine (examples/bin/realms.c)

  # What it says before it has a map, and how it leaves. crates/examples/tests/all/realms.rs
  # has the tests of the page and of the saved game, and examples/test/realms_*_test.c
  # those of the map, of the rules and of the realms that the machine leads.

  Background:
    Given a reset processor
    And a file workspace
    And the root has the C tools
    And the root has the sample program "echo"
    And the root has the file "bin/realms.c" from "examples/bin/realms.c"
    And the root has the file "lib/realms/land.h" from "examples/lib/realms/land.h"
    And the root has the file "lib/realms/fast.asm" from "examples/lib/realms/fast.asm"
    And the root has the file "lib/realms/rules.h" from "examples/lib/realms/rules.h"
    And the root has the file "lib/realms/minds.h" from "examples/lib/realms/minds.h"
    And the root has the file "lib/realms/near.asm" from "examples/lib/realms/near.asm"
    And the root has the file "lib/realms/page.asm" from "examples/lib/realms/page.asm"

  Scenario: Another argument
    When I enter the shell command "realms -x || echo failed $?"
    Then the shell shows "-x"
    And the shell shows "usage: realms"
    And the shell shows "failed 1"

  Scenario: The peoples, and Esc
    When I enter the shell command "realms && echo status $?"
    Then the shell shows "Which people do you lead?"
    When I press "\e"
    Then the shell shows "status 0"

  Scenario: The keys
    When I enter the shell command "realms"
    And I press "o?"
    Then screen row 5 contains "make the sector a farm, a mine, a town"

  Scenario: Back to the shell without saving
    When I enter the shell command "realms && echo status $?"
    And I press "o?x:q!\r"
    Then the shell shows "status 0"
