Feature: Analog clock in C (examples/bin/clock.c)

  # The shell host stops a running program at its first frame (BRK) when no
  # key is waiting, so the steps below see the first drawn frame. Hires
  # pixels are bank 2 offset $(y*320+x).

  Background:
    Given a reset processor
    And a file workspace
    And the root has the C tools
    And the root has the file "bin/clock.c" from "examples/bin/clock.c"

  Scenario: The opening face
    Given the host time is "2026-12-14 03:00:00"
    When I enter the shell command "clock"
    Then memory $0028 is $01
    And bank 2 offset $2620 is $0C
    And bank 2 offset $8A20 is $05

  Scenario: Three o'clock hands
    Given the host time is "2026-12-14 03:00:00"
    When I enter the shell command "clock"
    Then bank 2 offset $8A48 is $0E
    And bank 2 offset $38E0 is $05

  Scenario: Numbers stand outside the rim at 12 and 6
    Given the host time is "2026-12-14 03:00:00"
    When I enter the shell command "clock"
    Then bank 2 has pixels of color 12 in rows 20 to 27
    And bank 2 has pixels of color 12 in rows 192 to 199

  Scenario: The digital line is written at the top
    Given the host time is "2026-12-14 09:05:07"
    When I enter the shell command "clock"
    Then bank 2 has pixels of color 12 in rows 8 to 15
    And bank 2 offset $0000 is $00

  Scenario: A key quits to the text page
    Given the host time is "2026-12-14 03:00:00"
    When I enter the shell command "clock"
    And I press " "
    Then memory $0028 is $00
    And the shell prompt is "/$ "
