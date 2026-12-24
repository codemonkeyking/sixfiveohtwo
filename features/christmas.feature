Feature: Christmas demos in C (examples/bin/carols.c and xmas.c, ADR 0115)

  Background:
    Given a reset processor
    And a file workspace
    And the root has the file "bin/carols.h" from "examples/bin/carols.h"
    And the root has the file "lib/carols/songs" from "examples/lib/carols/songs"

  Scenario: carols plays its songs and returns
    Given the root has the file "bin/carols.c" from "examples/bin/carols.c"
    And a mounted root
    And the sound is recorded
    When I enter the shell command "carols"
    And the program runs to its end
    Then the shell shows "Jingle Bells"
    And the shell shows "Silent Night"
    And both voices played and are off
    And the shell prompt is "/$ "

  Scenario: A key quits the tree
    Given the root has the file "bin/xmas.c" from "examples/bin/xmas.c"
    And a mounted root
    And the sound is recorded
    When I enter the shell command "xmas"
    And the program runs for 12 seconds
    Then memory $0028 is $01
    When I press "x"
    Then memory $0028 is $00
    And memory $0027 is $00
    And both voices played and are off
    And the shell prompt is "/$ "

  Scenario: A key quits the tree while the recording plays
    Given the root has the file "bin/xmas.c" from "examples/bin/xmas.c"
    And the root has the file "bin/whistle.mp3" from "examples/bin/whistle.mp3"
    And a mounted root
    And the sound is recorded
    When I enter the shell command "xmas"
    And the program runs for 50 seconds
    Then the recording is playing
    And 0 notes were played
    When I press "x"
    Then the recording is over
    And memory $0028 is $00
    And the shell prompt is "/$ "

  Scenario: The music follows the recording
    Given the root has the file "bin/xmas.c" from "examples/bin/xmas.c"
    And the root has the file "bin/whistle.mp3" from "examples/bin/whistle.mp3"
    And a mounted root
    And the sound is recorded
    When I enter the shell command "xmas"
    And the program runs for 66 seconds
    Then the recording is over
    When I press "x"
    Then both voices played and are off
