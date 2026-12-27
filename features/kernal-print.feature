Feature: Block printing (ADR 0116)

  Background:
    Given a reset processor
    And a file workspace
    And the root has the C tools

  Scenario: A program prints a string and a buffer
    Given I write the file "say.asm":
      """
      .include "include/kernal.asm"
      * = $0A00
        LDA #<TEXT1
        STA TXTPTR
        LDA #>TEXT1
        STA TXTPTRH
        JSR KPRINT
        LDA #<TEXT2
        STA TXTPTR
        LDA #>TEXT2
        STA TXTPTRH
        LDA #5
        STA LINLEN
        LDA #0
        STA LINLENH
        JMP KPRINTN
      TEXT1:
        .text "one"
        .byte 10
        .text "two"
        .byte 13, 0
      TEXT2:
        .text "three!"
      """
    And the root has the system includes
    And a mounted root
    When I enter the shell command "./say.asm"
    Then the shell shows "one\ntwo\nthree"
    And the shell does not show "three!"

  Scenario: Printing can be redirected to a file
    Given I write the file "say.c":
      """
      #include <stdio.h>
      #include <six.h>
      int main(void) {
        k_print("one\ntwo\n");
        k_printn("three!", 5);
        printf(" and %d\nend\n", 4);
        return 0;
      }
      """
    And a mounted root
    When I enter the shell command "./say.c > out.txt"
    Then the file "out.txt" holds text "one\ntwo\nthree and 4\nend\n"
    And the shell prompt is "/$ "
