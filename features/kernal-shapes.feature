Feature: Hires shapes (ADR 0118)

  Background:
    Given a reset processor
    And a file workspace

  Scenario: A program fills a polygon
    Given I write the file "tri.asm":
      """
      .include "include/kernal.asm"
      WORK = $3000
      * = $0A00
        LDA #<POINTS
        STA POLYPTR
        LDA #>POINTS
        STA POLYPTRH
        LDA #<WORK
        STA POLYWRK
        LDA #>WORK
        STA POLYWRKH
        LDY #3
        LDA #12
        JMP KFPOLY
      POINTS:
        .byte 100, 0, 40, 0
        .byte 140, 0, 80, 0
        .byte 60, 0, 80, 0
      """
    And the root has the system includes
    And a mounted root
    When I enter the shell command "./tri.asm"
    Then bank 2 has pixels of color 12 in rows 40 to 40
    And bank 2 has pixels of color 12 in rows 60 to 60
    And bank 2 has pixels of color 12 in rows 80 to 80
