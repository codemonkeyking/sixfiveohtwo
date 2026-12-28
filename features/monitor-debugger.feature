Feature: Breakpoints and steps in the monitor (ADR 0187)

  Background:
    Given a reset processor
    And a file workspace

  Scenario: A program stops at a name and goes on
    Given I write text "* = $0A00\nmain:\n  LDX #2\nloop:\n  DEX\n  BNE loop\n  RTS\n" to "p.asm"
    When I enter the shell command "mon p.asm"
    And I enter the monitor command "BP @loop"
    Then the shell shows "$0A02 loop"
    When I enter the monitor command "G @main"
    Then the shell shows "break"
    And the shell shows "loop:\n$0A02: CA"
    When I enter the monitor command "S"
    Then the shell shows "BNE $0A02 ; loop"
    When I enter the monitor command "BP @loop"
    And I enter the monitor command "G"
    Then the shell shows "A=$00 N=0 Z=1"
