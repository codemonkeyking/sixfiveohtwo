Feature: The mini-C compiler (ADR 0086)

  Background:
    Given a reset processor
    And a file workspace
    And the root has the mini-C compiler

  Scenario: Hello world compiles and runs
    Given the root has the file "hello.c" from "examples/mcc/hello.c"
    When I enter the shell command "mcc hello.c"
    Then the shell prompt is "/$ "
    When I enter the shell command "./hello.asm"
    Then the shell shows "Hello, World!"
    And the shell shows "answer: -8 x%"

  Scenario: The output touches no zero page below $C0
    Given the root has the file "hello.c" from "examples/mcc/hello.c"
    When I enter the shell command "mcc hello.c"
    Then the file "hello.asm" writes no zero page below $C0
    And the file "lib/mcc/crt.asm" writes no zero page below $C0
    And the file "lib/mcc/stdio.asm" writes no zero page below $C0

  Scenario: Locals, nested calls, and the printf conversions
    Given the root has the file "calc.c" from "examples/mcc/calc.c"
    When I enter the shell command "mcc calc.c"
    And I enter the shell command "./calc.asm"
    Then the shell shows "-8|Z|ok|%|32000"
    And the shell shows "!"

  Scenario: Running the compiler twice in a row
    Given the root has the file "hello.c" from "examples/mcc/hello.c"
    When I enter the shell command "mcc hello.c"
    And I enter the shell command "mcc hello.c"
    And I enter the shell command "./hello.asm"
    Then the shell shows "Hello, World!"
    And there is no file "hello.asm.tmp"

  Scenario: A missing header is reported
    Given I write text "#include <nope.h>\nint main(void) { return 0; }\n" to "bad.c"
    When I enter the shell command "mcc bad.c"
    Then the shell shows "bad.c:1: cannot open <nope.h>"
    And there is no file "bad.asm"

  Scenario: An unsupported statement leaves the old output alone
    Given I write text "int main(void) {\n  while (1) { }\n}\n" to "loop.c"
    And I write text "old" to "loop.asm"
    When I enter the shell command "mcc loop.c"
    Then the shell shows "loop.c:2: unsupported: while"
    And the file "loop.asm" holds text "old"
    And there is no file "loop.asm.tmp"

  Scenario: A source without main is reported
    Given I write text "int f(void) { return 1; }\n" to "nomain.c"
    When I enter the shell command "mcc nomain.c"
    Then the shell shows "nomain.c:1: no main function"

  Scenario: No argument prints the usage
    When I enter the shell command "mcc"
    Then the shell shows "usage: mcc file.c"

  Scenario: Arithmetic and bitwise operators
    Given the root has the file "ops.c" from "examples/mcc/ops.c"
    When I enter the shell command "mcc ops.c"
    And I enter the shell command "./ops.asm"
    Then the shell shows "14 20"
    And the shell shows "-3 -1 -3 1"
    And the shell shows "16 -4 51 -6 10"
    And the shell shows "0 0"
    And the shell shows "30000 0 0"
    And the shell shows "10 -5"

  Scenario: Comparison and logical operators give 0 or 1
    Given the root has the file "ops.c" from "examples/mcc/ops.c"
    When I enter the shell command "mcc ops.c"
    And I enter the shell command "./ops.asm"
    Then the shell shows "1 1 0 0 1"
    And the shell shows "0 1 1 1"

  Scenario: if, else, and the conditional expression
    Given the root has the file "branch.c" from "examples/mcc/branch.c"
    When I enter the shell command "mcc branch.c"
    And I enter the shell command "./branch.asm"
    Then the shell shows "9 7"
    And the shell shows "-1 0 1"
    And the shell shows "10 20"
    And the shell shows "3"

  Scenario: The skipped side of a condition has no effect
    Given the root has the file "branch.c" from "examples/mcc/branch.c"
    When I enter the shell command "mcc branch.c"
    And I enter the shell command "./branch.asm"
    Then the shell shows "done"
    And the shell does not show "#"

  Scenario: An else belongs to the nearest if
    Given the root has the file "branch.c" from "examples/mcc/branch.c"
    When I enter the shell command "mcc branch.c"
    And I enter the shell command "./branch.asm"
    Then the shell shows "y"

  Scenario: A loop is still unsupported
    Given I write text "int main(void) {\n  while (1) { }\n}\n" to "loop2.c"
    When I enter the shell command "mcc loop2.c"
    Then the shell shows "loop2.c:2: unsupported: while"
    And there is no file "loop2.asm"
