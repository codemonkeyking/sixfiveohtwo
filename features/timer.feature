Feature: Interval timer (ADR 0113)

  Background:
    Given a reset processor
    And a file workspace
    And the root has the C tools

  Scenario: A C program sleeps on the timer
    Given I write the file "ticks.c":
      """
      #include <stdio.h>
      #include <six.h>
      int main(void) {
        TMRPER = 1000;
        TMRCTL = TMRRUN;
        while (TMRCNT < 5) TMRHALT = 0;
        printf("%u\n", TMRCNT);
        return 0;
      }
      """
    And a mounted root
    When I enter the shell command "./ticks.c"
    Then the shell shows "5\n"
    And the shell prompt is "/$ "

  Scenario: sleep waits whole seconds
    Given the root has the sample program "sleep"
    And a mounted root
    When I enter the shell command "sleep 2"
    Then at least 2046000 cycles pass
    And the shell shows "sleep 2\n/$ "

  Scenario: Keys typed during sleep reach the shell
    Given the root has the sample program "sleep"
    And a mounted root
    When I enter the shell command "sleep 1" and type "ls\r"
    Then at least 1023000 cycles pass
    And the shell shows "bin/"

  Scenario Outline: sleep rejects a bad argument
    Given the root has the sample program "sleep"
    And a mounted root
    When I enter the shell command "<command>"
    Then the shell shows "usage: sleep seconds"

    Examples:
      | command   |
      | sleep     |
      | sleep 256 |
      | sleep x   |
      | sleep 1 2 |

  Scenario: A failing sleep drops the queued lines
    Given the root has the sample program "sleep"
    And I write the file "two.asm":
      """
      * = $0A00
        LDA #<first
        STA $A0
        LDA #>first
        STA $A1
        JSR $D933
        LDA #<next
        STA $A0
        LDA #>next
        STA $A1
        JMP $D933
      first:
        .text "sleep x"
        .byte 0
      next:
        .text "mkdir ran"
        .byte 0
      """
    And a mounted root
    When I enter the shell command "./two.asm"
    Then the shell shows "usage: sleep seconds"
    And there is no file "ran"

  Scenario: An IRQ handler counts ticks while the program halts
    Given the root has the example program "ticks"
    And a mounted root
    When I enter the shell command "./ticks.asm"
    Then at least 5115000 cycles pass
    And the shell shows "1 2 3 4 5"
