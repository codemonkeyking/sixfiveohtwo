Feature: Commands that are programs of /bin (ADR 0151)

  Background:
    Given a reset processor
    And a file workspace
    And I write text "one two\nthree\n" to "a.txt"
    And I write text "Three\n  JSR KCOUT\n" to "b.txt"
    And a mounted root

  Scenario: cp copies every byte
    Given I write the file "raw" with the bytes "00 04 0A 0D 1A 80 FF"
    When I enter the shell command "cp raw copy"
    Then the file "copy" is the same as "raw"

  Scenario: cp copies into a directory
    When I enter the shell command "mkdir docs"
    And I enter the shell command "cp *.txt docs"
    Then the file "docs/a.txt" is the same as "a.txt"
    And the file "docs/b.txt" is the same as "b.txt"

  Scenario: cp leaves the destination when it cannot copy
    When I enter the shell command "cp nope b.txt"
    Then the shell shows "cp: nope: No such file or directory"
    And the file "b.txt" contains "KCOUT"

  Scenario: head shows the start of its input
    When I enter the shell command "cat a.txt b.txt | head -n 1"
    Then the shell shows "head -n 1\none two\n/$ "

  Scenario: wc counts
    When I enter the shell command "wc a.txt"
    Then the shell shows "       2       3      14 a.txt\n"
    When I enter the shell command "wc -l a.txt b.txt"
    Then the shell shows "       4 total\n"

  Scenario: grep names the file of a line
    When I enter the shell command "grep KCOUT a.txt b.txt"
    Then the shell shows "b.txt\nb.txt:  JSR KCOUT\n/$ "

  Scenario: grep takes options together
    When I enter the shell command "grep -in three a.txt b.txt"
    Then the shell shows "a.txt:2:three\nb.txt:1:Three\n"

  Scenario: grep reads a pipe
    When I enter the shell command "ls | grep b."
    Then the shell shows "grep b.\nb.txt\n/$ "

  Scenario: A failed command stops queued lines
    Given I write the file "q.asm":
      """
      PATHPTR = $A0
      PATHPTRH = $A1
      SYSQUEUE = $D933
      * = $A000
        LDA #<first
        STA PATHPTR
        LDA #>first
        STA PATHPTRH
        JSR SYSQUEUE
        LDA #<second
        STA PATHPTR
        LDA #>second
        STA PATHPTRH
        JMP SYSQUEUE
      first:
        .text "rm nope"
        .byte 0
      second:
        .text "cat a.txt"
        .byte 0
      """
    When I enter the shell command "./q.asm"
    Then the shell shows "rm: nope: No such file or directory"
    And the shell does not show "three"

  Scenario: sort puts lines in order
    Given the root has the C tools
    And the root has the file "bin/sort.c" from "examples/bin/sort.c"
    And I write text "10 b\n9 a\n10 b\n" to "n"
    When I enter the shell command "sort n a.txt"
    Then the shell shows "sort n a.txt\n10 b\n10 b\n9 a\none two\nthree\n/$ "
    When I enter the shell command "cat n | sort -nu"
    Then the shell shows "9 a\n10 b\n/$ "
    When I enter the shell command "sort bin || cat a.txt"
    Then the shell shows "sort: bin: cannot read\none two\nthree\n/$ "

  Scenario: diff tells what changed
    Given the root has the C tools
    And the root has the file "bin/diff.c" from "examples/bin/diff.c"
    And I write text "a\nb\nc\nd\ne\n" to "old"
    And I write text "a\nB\nc\ne\nf\ng" to "new"
    When I enter the shell command "diff old new"
    Then the shell shows "diff old new\n2c2\n< b\n---\n> B\n4d3\n< d\n5a5,6\n> f\n> g\n\ No newline at end of file\n/$ "
    When I enter the shell command "diff old old && cat a.txt"
    Then the shell shows "diff old old && cat a.txt\none two\nthree\n/$ "
    When I enter the shell command "cat new | diff -q old - || cat a.txt"
    Then the shell shows "Files old and - differ\none two\n"
