Feature: Real-time clock (examples/bin/date.asm)

  Background:
    Given a reset processor
    And a file workspace

  Scenario: date prints the host time
    Given the host time is "2026-12-14 09:05:07"
    And the root has the sample program "date"
    And a mounted root
    When I enter the shell command "date"
    Then the shell shows "2026-12-14 09:05:07\n/$ "
