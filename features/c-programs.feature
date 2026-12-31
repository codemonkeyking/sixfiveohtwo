Feature: C programs in the OS shell (ADR 0071)

  Background:
    Given a reset processor
    And a file workspace
    And the root has the C tools

  Scenario: A C file runs by path
    Given the root has the file "hello.c" from "examples/hello.c"
    When I enter the shell command "./hello.c"
    Then the shell shows "HELLO"
    And the shell prompt is "/$ "

  Scenario: C output redirects to a file
    Given the root has the file "hello.c" from "examples/hello.c"
    When I enter the shell command "./hello.c > out.txt"
    Then the file "out.txt" holds text "HELLO\n"

  Scenario: A C program gets every word of the line
    Given the root has the file "bin/c.c" from "examples/bin/cecho.c"
    When I enter the shell command "c 1 2 3 4 5 6 7 8 9 10"
    Then the shell shows "11 1 2 3 4 5 6 7 8 9 10"
    When I enter the shell command "c 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1"
    Then the shell shows "\n127 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1\n/$ "

  Scenario: A C program in /bin gets argc and argv
    Given the root has the file "bin/cecho.c" from "examples/bin/cecho.c"
    When I enter the shell command "cecho one two"
    Then the shell shows "3 one two"
    When I enter the shell command "cecho 'one  two' 'three'"
    Then the shell shows "3 one  two three"
    And the shell prompt is "/$ "

  Scenario: Assembly in /bin takes precedence over C
    Given the root has the file "bin/hi.c" from "examples/hello.c"
    And I write text "* = $0A00\n  LDA #$41\n  JMP $FDED\n" to "bin/hi.asm"
    When I enter the shell command "hi"
    Then the shell shows "A"
    And the shell does not show "HELLO"

  Scenario: six.h reaches the kernal
    Given the root has the file "kernal.c" from "crates/cc/testdata/kernal.c"
    When I enter the shell command "./kernal.c"
    Then the shell shows "120000 -120000 300 1 31"
    And bank 2 offset $190A is $05
    And memory $0028 is $00

  Scenario: stdio reads and writes files in the root
    Given the root has the file "stdio.c" from "crates/cc/testdata/stdio.c"
    When I enter the shell command "./stdio.c"
    Then the shell shows "got abc"
    And the shell shows "1 1"
    And the file "t.txt" holds text "abc\n"
    And the shell shows "ren 0 -1"
    And the file "w.txt" holds text "r\n"
    And there is no file "v.txt"

  Scenario: A compile error is reported
    Given I write text "int main( {\n" to "bad.c"
    When I enter the shell command "./bad.c"
    Then the shell shows "./bad.c: bad.c:1: "
    And the shell prompt is "/$ "

  Scenario: A root without a compiler
    Given the root has the file "hello.c" from "examples/hello.c"
    When I enter the shell command "rm bin/mcc"
    And I enter the shell command "./hello.c"
    Then the shell shows "./hello.c: no C compiler: /bin/mcc is missing"

  Scenario: A root without the second half of the compiler
    Given the root has the file "hello.c" from "examples/hello.c"
    When I enter the shell command "rm bin/mcg65"
    And I enter the shell command "./hello.c"
    Then the shell shows "./hello.c: no C compiler: /bin/mcg65 is missing"

  Scenario: cplot draws frames until a key
    Given the root has the file "bin/cplot.c" from "examples/bin/cplot.c"
    When I enter the shell command "cplot"
    And I press "q"
    Then the shell prompt is "/$ "
    And memory $0028 is $00

  Scenario: A C program writes to the standard streams in /dev
    Given the root has the file "dev.c" from "crates/cc/testdata/dev.c"
    And I write text "in\n" to "in.txt"
    When I enter the shell command "./dev.c < in.txt > out.txt"
    Then the shell shows "err"
    And the shell does not show "err\nout\n"
    And the file "out.txt" holds text "out\nin\n"

  Scenario: /dev/stdout draws on the screen without a redirect
    Given the root has the file "dev.c" from "crates/cc/testdata/dev.c"
    When I enter the shell command "./dev.c"
    Then the shell shows "out"
    And the shell shows "err"

  Scenario: A C program reads typed keys from /dev/tty
    Given the root has the file "ttyread.c" from "crates/cc/testdata/ttyread.c"
    When I enter the shell command "./ttyread.c > out.txt" and type "k"
    Then the file "out.txt" holds text "got k"

  Scenario: A C program uses null, zero, tty, rtc and random in /dev
    Given the root has the file "devmore.c" from "crates/cc/testdata/devmore.c"
    When I enter the shell command "./devmore.c > out.txt"
    Then the shell shows "tty"
    And the file "out.txt" holds text "ZR20"
