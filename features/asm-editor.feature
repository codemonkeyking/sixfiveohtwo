Feature: vi, the /bin editor run from the OS shell

  Background:
    Given a reset processor
    And a file workspace

  Scenario: Open a two-line file
    Given I write text "LDA #1\nRTS\n" to "t.asm"
    When I edit "t.asm"
    Then the editor is open
    And editor row 0 is "LDA #1"
    And editor row 1 is "RTS"
    And the editor status shows "t.asm  line 1"

  Scenario: A missing file opens an empty buffer
    When I edit "new.asm"
    Then the editor status shows "new.asm [new]"
    And there is no file "new.asm"

  Scenario: Down onto a shorter line clamps the column
    Given I write text "LDA #1\nRTS\n" to "t.asm"
    When I edit "t.asm"
    And I press "$jx"
    Then editor row 1 is "RT"

  Scenario: Type, write, and quit
    Given I write text "RTS\n" to "t.asm"
    When I edit "t.asm"
    And I press "ONOP\e"
    Then the editor status shows "[+]"
    When I press ":wq\r"
    Then the editor is closed
    And the file "t.asm" holds text "NOP\nRTS\n"
    And the shell prompt is "/$ "

  Scenario: Duplicate a line
    Given I write text "NOP\n" to "t.asm"
    When I edit "t.asm"
    And I press "yyp:w\r"
    Then the file "t.asm" holds text "NOP\nNOP\n"

  Scenario: Quit is refused with unsaved changes
    Given I write text "RTS\n" to "t.asm"
    When I edit "t.asm"
    And I press "x:q\r"
    Then the editor is open
    And the editor status shows "unsaved changes"
    When I press ":q!\r"
    Then the editor is closed
    And the file "t.asm" holds text "RTS\n"

  Scenario: vi without a path is rejected
    Given the root has the sample program "vi"
    When I enter the shell command "vi"
    Then the shell shows "vi: missing operand"
    And the editor is closed

  Scenario: Page forward and back
    Given I write 100 numbered lines to "t.asm"
    When I edit "t.asm"
    And I press "^F"
    Then editor row 0 is "line 22"
    And the editor status shows "line 22"
    When I press "^B"
    Then editor row 0 is "line 1"
    And the editor status shows "line 23"

  Scenario: Go to the last line from the command line
    Given I write 50 numbered lines to "t.asm"
    When I edit "t.asm"
    And I press ":$\r"
    Then the editor status shows "line 50"

  Scenario: Replace mode overwrites an operand
    Given I write text "LDA #1\n" to "t.asm"
    When I edit "t.asm"
    And I press "$R"
    Then the editor status shows "-- REPLACE --"
    When I press "42\e:w\r"
    Then the file "t.asm" holds text "LDA #42\n"

  Scenario: Tab inserts spaces up to the next stop of four
    Given I write text "\n" to "t.asm"
    When I edit "t.asm"
    And I press "i\tX\tY\tZ"
    And I press "ab\t\e:w\r"
    Then the file "t.asm" holds text "    X   Y   Zab \n"

  Scenario: Tab on a stop moves a full stop
    Given I write text "\n" to "t.asm"
    When I edit "t.asm"
    And I press "iABCD\tE\e:w\r"
    Then the file "t.asm" holds text "ABCD    E\n"

  Scenario: Tab in replace mode changes nothing
    Given I write text "ABC\n" to "t.asm"
    When I edit "t.asm"
    And I press "R\t\e:w\r"
    Then the file "t.asm" holds text "ABC\n"

  Scenario: Replace one character
    Given I write text "LDX #1\n" to "t.asm"
    When I edit "t.asm"
    And I press "llrY:w\r"
    Then the file "t.asm" holds text "LDY #1\n"

  Scenario: Yank two lines and put them above
    Given I write text "A\nB\nC\nD\n" to "t.asm"
    When I edit "t.asm"
    And I press "j2YGP:w\r"
    Then the file "t.asm" holds text "A\nB\nC\nB\nC\nD\n"

  Scenario: Yank a word and put it after the cursor
    Given I write text "LDA #1\n" to "t.asm"
    When I edit "t.asm"
    And I press "yw$p:w\r"
    Then the file "t.asm" holds text "LDA #1LDA \n"

  Scenario: Yank to the end of the line
    Given I write text "STA $0400\n" to "t.asm"
    When I edit "t.asm"
    And I press "4ly$0P:w\r"
    Then the file "t.asm" holds text "$0400STA $0400\n"

  Scenario: A count moves and jumps
    Given I write 50 numbered lines to "t.asm"
    When I edit "t.asm"
    And I press "10j"
    Then the editor status shows "line 11"
    When I press "25G"
    Then the editor status shows "line 25"

  Scenario: Find a word and change it
    Given I write text "LDA one\nSTA two\nRTS\n" to "t.asm"
    When I edit "t.asm"
    And I press "/two\rcwthree\e:w\r"
    Then the file "t.asm" holds text "LDA one\nSTA three\nRTS\n"

  Scenario: Replace a word in every line
    Given I write text "LDA a\nADC a\nSTA b\n" to "t.asm"
    When I edit "t.asm"
    And I press ":%s/ a/ sum/\r:w\r"
    Then the file "t.asm" holds text "LDA sum\nADC sum\nSTA b\n"

  Scenario: Undo a deleted line
    Given I write text "LDA #1\nRTS\n" to "t.asm"
    When I edit "t.asm"
    And I press "ddu:w\r"
    Then the file "t.asm" holds text "LDA #1\nRTS\n"

  Scenario: Change up to a character and repeat it
    Given I write text "LDA (PTR),Y\nSTA (PTR),Y\n" to "t.asm"
    When I edit "t.asm"
    And I press "f(lct)SRC\ej0f(l.:w\r"
    Then the file "t.asm" holds text "LDA (SRC),Y\nSTA (SRC),Y\n"

  Scenario: Delete to the end of the file
    Given I write text "A\nB\nC\n" to "t.asm"
    When I edit "t.asm"
    And I press "jdG:w\r"
    Then the file "t.asm" holds text "A\n"

  Scenario: Nothing found cancels the change
    Given I write text "NOP\n" to "t.asm"
    When I edit "t.asm"
    And I press "cfx"
    Then the editor status shows "not found"
