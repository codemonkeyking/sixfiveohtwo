Feature: The file device

  Background:
    Given a reset processor
    And a file workspace

  Scenario: A program writes a file through the port
    Given I write the file "port.asm":
      """
      * = $0800
        LDA #<path
        STA $D0C4
        LDA #>path
        STA $D0C5
        LDA #1
        STA $D0C3
        LDA #1
        STA $D0C0
        LDA #<data
        STA $D0C6
        LDA #>data
        STA $D0C7
        LDA #2
        STA $D0C8
        LDA #0
        STA $D0C9
        LDA #3
        STA $D0C0
        LDA #4
        STA $D0C0
        RTS
      path:
        .byte $6F,$75,$74,$2E,$74,$78,$74,0
      data:
        .byte $4F,$4B
      """
    And a mounted root
    When I enter the shell command "./port.asm"
    Then the file "out.txt" holds text "OK"

  Scenario: An existing program still reads and writes files
    Given I write text "hi\n" to "a.txt"
    And a mounted root
    When I enter the shell command "cat a.txt > b.txt"
    Then the file "b.txt" holds text "hi\n"
    When I enter the shell command "cat b.txt"
    Then the shell shows "hi"
