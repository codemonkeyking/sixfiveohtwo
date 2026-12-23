Feature: Sprites (ADR 0119)

  Background:
    Given a reset processor
    And a file workspace

  Scenario: A program turns a sprite and draws the picture
    Given I write the file "turn.asm":
      """
      .include "include/kernal.asm"
      PICTURE = $3000
      EIGHTH  = 32
      * = $0A00
        LDA #<PICTURE
        STA BLKDST
        STA LINPTR
        LDA #>PICTURE
        STA BLKDSTH
        STA LINPTRH
        LDA #128
        STA LINLEN
        LDA #0
        STA LINLENH
        LDA #$99
        JSR KMFILL
        LDA #4
        JSR KSPRPUT
        LDA #4
        LDX #7
        LDY #EIGHTH
        JSR KSPRTURN
        LDA #100
        STA BITX
        LDA #0
        STA BITXH
        LDY #40
        LDX #$20
        LDA #7
        JMP KTRNDRAW
      """
    And the root has the system includes
    And a mounted root
    When I enter the shell command "./turn.asm"
    Then bank 2 has pixels of color 41 in rows 37 to 37
    And bank 2 has pixels of color 41 in rows 58 to 58

  Scenario: A program writes a sprite and draws it
    Given I write the file "spr.asm":
      """
      .include "include/kernal.asm"
      PICTURE = $3000
      * = $0A00
        LDA #<PICTURE
        STA BLKDST
        STA LINPTR
        LDA #>PICTURE
        STA BLKDSTH
        STA LINPTRH
        LDA #128
        STA LINLEN
        LDA #0
        STA LINLENH
        LDA #$99
        JSR KMFILL
        LDA #4
        JSR KSPRPUT
        LDA #100
        STA BITX
        LDA #0
        STA BITXH
        LDY #40
        LDX #$20
        LDA #4
        JMP KSPRDRAW
      """
    And the root has the system includes
    And a mounted root
    When I enter the shell command "./spr.asm"
    Then bank 2 has pixels of color 41 in rows 40 to 40
    And bank 2 has pixels of color 41 in rows 55 to 55
