Feature: The startup screen (examples/bin/splash.asm, ADR 0129)

  Background:
    Given a reset processor
    And a file workspace
    And the root has the sample program "splash"
    And a mounted root

  Scenario: splash shows the bitmap until a key, which the shell does not get
    When I enter the shell command "splash"
    Then memory $0028 is $01
    When I press "x"
    Then memory $0028 is $00
    And memory $0027 is $00
    And the shell shows "splash\n/$ "

  Scenario: splash ends by itself
    When I enter the shell command "splash"
    And the program runs to its end
    Then memory $0028 is $00
    And the shell shows "splash\n/$ "
