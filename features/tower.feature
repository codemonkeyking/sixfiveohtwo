Feature: Rules for a model railroad (examples/bin/tower.c)

  # What it says before it has a page. crates/examples/tests/all/tower.rs has the
  # tests of the page and of the track, and examples/test/tower_test.c those of the
  # rules.

  Background:
    Given a reset processor
    And a file workspace
    And the root has the C tools
    And the root has the sample program "echo"
    And the root has the file "bin/tower.c" from "examples/bin/tower.c"
    And the root has the file "lib/tower/acts.h" from "examples/lib/tower/acts.h"
    And the root has the file "lib/tower/rules.h" from "examples/lib/tower/rules.h"

  Scenario: No railroad
    When I enter the shell command "tower || echo failed $?"
    Then the shell shows "tower: no railroad; start six with -dcc"
    And the shell shows "failed 1"

  Scenario: Arguments that do not fit
    When I enter the shell command "tower -x || echo failed $?"
    Then the shell shows "usage: tower [-s] [rules]"
    And the shell shows "failed 1"
    When I enter the shell command "tower one two || echo many $?"
    Then the shell shows "many 1"

  Scenario: No such file
    When I enter the shell command "tower yard.rules || echo failed $?"
    Then the shell shows "tower: yard.rules: cannot open"
    And the shell shows "failed 1"

  Scenario: A rule with an error
    When I write the file "yard.rules":
      """
      # The yard
      when turnout 12 thrown then turnout 13 closed
      when turnout 12 open then stop
      """
    And I enter the shell command "tower yard.rules || echo failed $?"
    Then the shell shows "yard.rules:3: a turnout is thrown or closed"
    And the shell shows "failed 1"
