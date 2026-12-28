Feature: A debugger for C and assembly in the shell (ADR 0191)

  Background:
    Given a reset processor
    And a file workspace
    And the root has the debugger
    And I write the file "p.c":
      """
      #include <stdio.h>
      int add(int a, int b)
      {
        /* the sum */
        return a + b;
      }
      int main(int argc, char* argv[])
      {
        int i, n = 0;
        for (i = 1; i < 3; ++i)
          n = add(n, i);
        printf("%d of %d\n", n, argc);
        return 4;
      }
      """

  Scenario: Opening a program does not run it
    When I enter the shell command "dbx p.c"
    Then the shell shows "building p.c\n(dbx) "
    And the shell does not show "3 of"
    When I enter the shell command "quit"
    Then the shell prompt is "/$ "
    When I enter the shell command "ls"
    Then the shell shows "p.c"
    And the shell does not show "p.asm"
    And the shell does not show "p.img"

  Scenario: A source with an error
    Given I write text "int main(void) {\n  return x;\n}\n" to "bad.c"
    When I enter the shell command "dbx bad.c"
    Then the shell shows "bad.c:2: undeclared: x"
    And the shell prompt is "/$ "
    When I enter the shell command "dbx none.c"
    Then the shell shows "none.c: no such file"

  Scenario: Stops at a line
    When I enter the shell command "dbx p.c"
    And I enter the shell command "stop at 4"
    Then the shell shows "[1] stop at ^Qp.c^Q:5 (the next line with code)"
    When I enter the shell command "stop at 99"
    Then the shell shows "no code at line 99 or below"
    When I enter the shell command "run"
    Then the shell shows "stopped in add at line 5 in ^Qp.c^Q\n    5    return a + b;"
    When I enter the shell command "cont"
    Then the shell shows "stopped in add at line 5"
    When I enter the shell command "cont"
    Then the shell shows "3 of 1\nexecution completed, exit status is 4"

  Scenario: Stops in a function, the list of stops, and one less
    When I enter the shell command "dbx p.c"
    And I enter the shell command "stop in add"
    And I enter the shell command "stop at ^Qp.c^Q:13"
    And I enter the shell command "status"
    Then the shell shows "[1] stop in add, at ^Qp.c^Q:5\n[2] stop at ^Qp.c^Q:13"
    When I enter the shell command "delete 1"
    And I enter the shell command "status"
    Then the shell does not show "[1]"
    When I enter the shell command "run a b"
    Then the shell shows "3 of 3\nstopped in main at line 13"
    When I enter the shell command "stop in sub"
    Then the shell shows "no function sub"

  Scenario: Steps go into a call, and next goes over it
    When I enter the shell command "dbx p.c"
    And I enter the shell command "stop at 11"
    And I enter the shell command "run"
    And I enter the shell command "step"
    Then the shell shows "stopped in add at line 5"
    When I enter the shell command "where"
    Then the shell shows "line 5 in ^Qp.c^Q\nmain("
    And the shell shows "line 11 in ^Qp.c^Q"
    When I enter the shell command "delete 1"
    And I enter the shell command "next"
    And I enter the shell command "next"
    Then the shell shows "stopped in main at line 10"
    When I enter the shell command "next"
    Then the shell shows "stopped in main at line 11"
    When I enter the shell command "next"
    Then the shell shows "stopped in main at line 10"

  Scenario: Variables have their values and types
    Given I write the file "v.c":
      """
      struct node { int n; struct node* next; };
      char text[6] = "hi";
      int count(struct node* p)
      {
        int n = 0;
        while (p != 0) { ++n; p = p->next; }
        return n;
      }
      int main(void)
      {
        struct node a, b;
        a.n = -3; a.next = &b;
        b.n = 4; b.next = 0;
        {
          char n = 65;
          a.n = count(&a) + n - 70;
        }
        return a.n;
      }
      """
    When I enter the shell command "dbx v.c"
    And I enter the shell command "print n"
    Then the shell shows "the program is not running"
    When I enter the shell command "stop in count"
    And I enter the shell command "stop at 16"
    And I enter the shell command "run"
    And I enter the shell command "print n"
    Then the shell shows "n = 65 'A'"
    When I enter the shell command "cont"
    And I enter the shell command "where"
    Then the shell shows "count(p = $"
    And the shell shows "main(), line 16"
    When I enter the shell command "print p->next->n"
    Then the shell shows "p->next->n = 4"
    When I enter the shell command "print *p->next"
    Then the shell shows "*p->next = {n = 4, next = $0000}"
    When I enter the shell command "print text"
    Then the shell shows "text = ^Qhi^Q"
    When I enter the shell command "print b"
    Then the shell shows "no variable b here"

  Scenario: The source is listed
    When I enter the shell command "dbx p.c"
    And I enter the shell command "list 1,3"
    Then the shell shows "    1  #include <stdio.h>\n    2  int add(int a, int b)\n    3  {\n(dbx) "
    When I enter the shell command "list"
    Then the shell shows "    4    /* the sum */"
    And the shell shows "   13    return 4;\n(dbx) "

  Scenario: A crash shows its line
    Given I write text "int main(void)\n{\n  *(unsigned char*)0x0380 = 0x02;\n  (*(void (*)(void))0x0380)();\n  return 0;\n}\n" to "crash.c"
    When I enter the shell command "dbx crash.c"
    And I enter the shell command "run"
    Then the shell shows "stopped at $0380 (unknown) in main at line 4"
    And the shell prompt is "(dbx) "

  Scenario: Ctrl+C shows where an endless loop is
    Given I write text "int n;\nint main(void)\n{\n  while (1)\n    ++n;\n  return 0;\n}\n" to "loop.c"
    When I enter the shell command "dbx loop.c"
    And I enter the shell command "run" and press Ctrl+C
    Then the shell shows "interrupted in main at line "
    When I enter the shell command "cont" and press Ctrl+C
    Then the shell shows "interrupted in main at line "
    When I enter the shell command "quit"
    Then the shell prompt is "/$ "

  Scenario: What dbx does not know, or cannot do now
    When I enter the shell command "dbx p.c"
    And I enter the shell command "jump 4"
    Then the shell shows "unknown command: jump 4"
    When I enter the shell command "cont"
    Then the shell shows "the program is not running"
    When I enter the shell command "where"
    Then the shell shows "the program is not running"

  Scenario: A program in assembly
    Given I write text "* = $0A00\nmain:\n  JSR sub\n  RTS\nsub:\n  INY\n  RTS\n" to "p.asm"
    When I enter the shell command "dbx p.asm"
    And I enter the shell command "stop in sub"
    And I enter the shell command "run"
    Then the shell shows "stopped in sub at line 6"
    When I enter the shell command "where"
    Then the shell shows "sub(), line 6 in ^Qp.asm^Q\nmain(), line 3 in ^Qp.asm^Q"
