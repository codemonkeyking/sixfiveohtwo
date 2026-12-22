Feature: Sound device (ADR 0114)

  Background:
    Given a reset processor
    And a file workspace

  Scenario: beep plays three notes and stops
    Given the root has the example program "beep"
    And a mounted root
    And the sound is recorded
    When I enter the shell command "./beep.asm"
    Then note 1 is 440 Hz for 250 ms
    And note 2 is 554 Hz for 250 ms
    And note 3 is 659 Hz for 250 ms
    And 3 notes were played
    And the shell prompt is "/$ "
