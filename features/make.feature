Feature: make rebuilds only what changed (ADR 0095)

  make reads a Makefile, works out which targets are older than their
  prerequisites, and queues their commands for the shell to run.

  Background:
    Given a reset processor
    And a file workspace
    And the root has make and the mini-C compiler
    And I write the file "Makefile":
      """
      greet.asm:

      %.i: %.c
      <TAB>cpp $< > $@

      %.asm: %.i
      <TAB>mcc $<
      """
    And I write the file "greet.c":
      """
      #include <stdio.h>
      int main(void) {
        puts("made");
        return 0;
      }
      """

  Scenario: The first make runs both steps
    When I enter the shell command "make"
    Then the shell shows "cpp greet.c > greet.i"
    And the shell shows "mcc greet.i"
    When I enter the shell command "./greet.asm"
    Then the shell shows "made"

  Scenario: A second make finds nothing to do
    Given I enter the shell command "make"
    And the file "greet.c" is 60 seconds old
    And the file "greet.i" is 30 seconds old
    When I enter the shell command "make"
    Then the shell shows "make: 'greet.asm' is up to date."
    And the shell does not show "cpp greet.c"

  Scenario: Editing the source runs both steps again
    Given I enter the shell command "make"
    And the file "greet.asm" is 30 seconds old
    And the file "greet.i" is 60 seconds old
    And the file "greet.c" is 5 seconds old
    When I enter the shell command "make"
    Then the shell shows "cpp greet.c > greet.i"
    And the shell shows "mcc greet.i"

  Scenario: A missing source is an error
    Given I enter the shell command "make nothing.asm"
    Then the shell shows "No rule to make target nothing.asm"

  Scenario: A failing command stops the rest
    Given I write the file "bad.c":
      """
      int main(void) { return x; }
      """
    And I write the file "Makefile":
      """
      bad.asm:

      %.i: %.c
      <TAB>cpp $< > $@

      %.asm: %.i
      <TAB>mcc $<
      <TAB>echo unreachable
      """
    When I enter the shell command "make"
    Then the shell shows "cpp bad.c > bad.i"
    And the shell shows "mcc bad.i"
    And the shell does not show "echo unreachable"

  Scenario: The examples Makefile builds the hello binary through cpp, mcc and asm
    Given the root has make and the mini-C compiler
    And the root has the assembler
    And the root has the file "Makefile" from "examples/Makefile"
    And the root has the file "hello.c" from "examples/hello.c"
    When I enter the shell command "make"
    Then the shell shows "asm hello.asm"
    And there is a file "hello"
    When I enter the shell command "./hello"
    Then the shell shows "HELLO"
    When I enter the shell command "make"
    Then the shell shows "make: 'hello' is up to date."
