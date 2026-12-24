Feature: The mini-C preprocessor (ADR 0093)

  cpp expands macros, evaluates the conditional directives, inlines quoted
  includes and writes the result to standard output for mcc to compile.

  Background:
    Given a reset processor
    And a file workspace
    And the root has the mini-C compiler

  Scenario: Redirect the output to a file and compile it
    Given I write the file "greet.c":
      """
      #include <stdio.h>
      #define GREETING "salutations"
      int main(void) {
        puts(GREETING);
        return 0;
      }
      """
    When I enter the shell command "cpp greet.c > greet.i"
    And I enter the shell command "mcc greet.i"
    And I enter the shell command "./greet.asm"
    Then the shell shows "salutations"

  Scenario: Object-like macros nest, end at undef, and never expand themselves
    Given the root has the file "macros.c" from "examples/mcc/macros.c"
    When I enter the shell command "cpp macros.c > macros.i"
    And I enter the shell command "mcc macros.i"
    And I enter the shell command "./macros.asm"
    Then the shell shows "macros 257 256 a /* not */ b"
    And the shell shows "undef 7 self 3"

  Scenario: Nested macros
    Given I write text "#define BASE 256\n#define TOP (BASE + 1)\nint x = TOP;\n" to "t.c"
    When I enter the shell command "cpp t.c > t.i"
    Then the file "t.i" contains "(256"
    And the file "t.i" contains "+ 1)"

  Scenario: A name in a string is not replaced
    Given I write the file "t.c":
      """
      #define N 1
      char* s = "N";
      int y = N;
      """
    When I enter the shell command "cpp t.c > t.i"
    Then the file "t.i" contains:
      """
      "N"
      """
    And the file "t.i" contains "y = 1"

  Scenario: A macro defined twice differently is an error
    Given I write text "#define A 1\n#define A 2\n" to "t.c"
    When I enter the shell command "cpp t.c"
    Then the shell shows "t.c:2: redefined: A"

  Scenario: The player of the Christmas songs fits
    Given the root has the file "carols.h" from "examples/bin/carols.h"
    And I write the file "t.c":
      """
      #include "carols.h"
      """
    When I enter the shell command "cpp t.c > t.i"
    Then the shell does not show "too long"
    And the file "t.i" contains "periods[]"
    And the file "t.i" contains "carol_tick(void)"

  Scenario: The pragmas for mcc pass through and the others do not
    Given I write text "#pragma resident\n#pragma static-locals (push, on)\nint a;\n#pragma paged\n" to "t.c"
    When I enter the shell command "cpp t.c > t.i"
    Then the file "t.i" contains "#pragma resident"
    And the file "t.i" contains "#pragma paged"
    And the file "t.i" does not contain "static-locals"

  Scenario: 512 long macros keep their texts apart
    Given I write a C file of 512 macros of 200 characters to "t.c"
    When I enter the shell command "cpp t.c > t.i"
    Then the shell does not show "t.c:"
    And the file "t.i" expands all 512 macros of 200 characters

  Scenario: One macro too many
    Given I write a C file of 513 macros of 20 characters to "t.c"
    When I enter the shell command "cpp t.c > t.i"
    Then the shell shows "t.c:513: too many macros"

  Scenario: A macro text over the limit is an error
    Given I write a C file of 1 macros of 230 characters to "t.c"
    When I enter the shell command "cpp t.c"
    Then the shell shows "t.c:1: macro text too long"

  Scenario: A function-like macro replaces its parameters
    Given I write text "#define SQ(x) ((x) * (x))\nint v = SQ(1 + 2);\n" to "t.c"
    When I enter the shell command "cpp t.c > t.i"
    Then the file "t.i" contains "((1 + 2) * (1 + 2))"

  Scenario: Stringize and paste
    Given I write text "#define S(a) #a\n#define J(a, b) a ## b\nchar* s = S(hi);\nint J(x, 1) = 3;\n" to "t.c"
    When I enter the shell command "cpp t.c > t.i"
    Then the file "t.i" contains:
      """
      "hi"
      """
    And the file "t.i" contains "x1"

  Scenario: A call with the wrong number of arguments is an error
    Given I write text "#define F(a, b) a\nint v = F(1);\n" to "t.c"
    When I enter the shell command "cpp t.c"
    Then the shell shows "wrong number of arguments to macro F"

  Scenario: Nested conditionals
    Given I write text "#define A 2\n#if A > 1 && defined(A)\nint x;\n#else\nint y;\n#endif\n" to "t.c"
    When I enter the shell command "cpp t.c > t.i"
    Then the file "t.i" contains "int x;"
    And the file "t.i" does not contain "int y;"

  Scenario: A missing endif
    Given I write text "#ifdef A\nint x;\n" to "t.c"
    When I enter the shell command "cpp t.c"
    Then the shell shows "unterminated #ifdef"

  Scenario: An unmatched endif
    Given I write text "int x;\n#endif\n" to "t.c"
    When I enter the shell command "cpp t.c"
    Then the shell shows "t.c:2: unmatched #endif"

  Scenario: An error directive stops
    Given I write text "#error stop here\n" to "t.c"
    When I enter the shell command "cpp t.c"
    Then the shell shows "#error stop here"

  Scenario: A quoted include names its own file in an error
    Given I write the file "main.c":
      """
      #include "defs.h"
      int main(void) { return 0; }
      """
    And I write text "\n\nint f(void) { 3 = 1; return 0; }\n" to "defs.h"
    When I enter the shell command "cpp main.c > main.i"
    And I enter the shell command "mcc main.i"
    Then the shell shows "defs.h:3: invalid assignment"

  Scenario: A missing quoted include is an error
    Given I write the file "t.c":
      """
      #include "nosuch.h"
      """
    When I enter the shell command "cpp t.c"
    Then the shell shows "t.c:1: cannot open nosuch.h"

  Scenario: A system include passes through
    Given I write text "#include <stdio.h>\nint main(void) { return 0; }\n" to "t.c"
    When I enter the shell command "cpp t.c > t.i"
    Then the file "t.i" contains "#include <stdio.h>"

  Scenario: A system header's register names
    Given I write text "#include <go65.h>\nvoid f(void) { SNDVOL = SNDON; }\n" to "t.c"
    When I enter the shell command "cpp t.c > t.i"
    Then the file "t.i" contains "#include <go65.h>"
    And the file "t.i" contains "(*(volatile unsigned char*)0x0930)"
    And the file "t.i" does not contain "SND"

  Scenario: A register name reaches the hardware
    Given I write the file "t.c":
      """
      #include <go65.h>
      int main(void) { HCHINK = 7; return 0; }
      """
    When I enter the shell command "cpp t.c > t.i"
    And I enter the shell command "mcc t.i"
    And I enter the shell command "./t.asm"
    Then memory $001B is $07

  Scenario: The same header from two files
    Given I write the file "defs.h":
      """
      #include <go65.h>
      #define LOUD (SNDVOL = 15)
      """
    And I write the file "t.c":
      """
      #include "defs.h"
      #include <go65.h>
      void f(void) { LOUD; }
      """
    When I enter the shell command "cpp t.c > t.i"
    Then the shell does not show ":"
    And the file "t.i" contains "0x0930)"
    And the file "t.i" contains "= 15)"

  Scenario: An error after a system header names its own line
    Given I write text "#include <go65.h>\n#include <stdio.h>\nint main(void) {\n  3 = 1;\n}\n" to "t.c"
    When I enter the shell command "cpp t.c > t.i"
    And I enter the shell command "mcc t.i"
    Then the shell shows "t.c:4: invalid assignment"

  Scenario: mcc compiles cpp
    When I enter the shell command "cpp bin/cpp.c > bin/cpp.i"
    And I enter the shell command "mcc bin/cpp.i"
    Then the shell does not show ".c:"
    And there is a file "bin/cpp.asm"

  Scenario: The cpp that mcc built writes the same text as the cc65 build
    Given the root has the file "macros.c" from "examples/mcc/macros.c"
    And the root has the compiler source under "stage"
    When I enter the shell command "cpp macros.c > a.i"
    And I enter the shell command "cpp stage/bin/mcc.c > stage/a.i"
    And I enter the shell command "cpp bin/cpp.c > bin/cpp.i"
    And I enter the shell command "mcc bin/cpp.i"
    And I enter the shell command "./bin/cpp.asm macros.c > b.i"
    And I enter the shell command "./bin/cpp.asm stage/bin/mcc.c > stage/b.i"
    Then the file "b.i" is the same as "a.i"
    And the file "stage/b.i" is the same as "stage/a.i"
