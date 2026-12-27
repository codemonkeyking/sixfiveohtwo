Feature: Swarm, a sprite game in C (examples/bin/swarm.c, ADR 0119)

  Scenario: The game starts from the shell and quits back to it
    Given a reset processor
    And a file workspace
    And the root has the C tools
    And the root has the file "bin/swarm.c" from "examples/bin/swarm.c"
    And a mounted root
    When I enter the shell command "swarm"
    Then memory $0028 is $01
    When I press "x"
    Then memory $0028 is $01
    When I press "q"
    Then memory $0028 is $00
    And memory $0027 is $00
    And the shell prompt is "/$ "
