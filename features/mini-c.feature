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

  Scenario: The output touches no zero page below $C0 but that of register variables
    Given the root has the file "hello.c" from "examples/mcc/hello.c"
    When I enter the shell command "mcc hello.c"
    Then the file "hello.asm" writes no zero page below $C0
    And the file "lib/mcc/crt.asm" writes no zero page below $C0 but $60 to $6F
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

  Scenario: A quoted include needs cpp
    Given I write the file "bad.c":
      """
      #include "x.h"
      int main(void) { return 0; }
      """
    When I enter the shell command "mcc bad.c"
    Then the shell shows "bad.c:1: run cpp first"
    And there is no file "bad.asm"

  Scenario: A define without cpp
    Given I write text "#define N 1\nint main(void) { return N; }\n" to "bad.c"
    When I enter the shell command "mcc bad.c"
    Then the shell shows "bad.c:1: run cpp first"
    And there is no file "bad.asm"

  Scenario: A line marker sets the file and line that errors report
    Given I write the file "bad.c":
      """
      #line 40 "orig.c"
      int main(void) {
        3 = 1;
      }
      """
    When I enter the shell command "mcc bad.c"
    Then the shell shows "orig.c:41: invalid assignment"

  Scenario: memcmp compares unsigned bytes
    Given I write the file "cmp.c":
      """
      #include <stdio.h>
      #include <string.h>
      int main(void) {
        printf("%d %d %d %d %d\n", memcmp("abc", "abd", 3) < 0, memcmp("abc", "abd", 2), memcmp("\xff", "a", 1) > 0,
          memcmp("a", "b", 0), memcmp("ba", "ab", 2) - 1);
        return 0;
      }
      """
    When I enter the shell command "mcc cmp.c"
    And I enter the shell command "./cmp.asm"
    Then the shell shows "1 0 1 0 0"

  Scenario: NULL is zero
    Given I write the file "null.c":
      """
      #include <stdio.h>
      int main(void) {
        printf("null %d\n", NULL == 0);
        return 0;
      }
      """
    When I enter the shell command "mcc null.c"
    And I enter the shell command "./null.asm"
    Then the shell shows "null 1"

  Scenario: An unsupported statement leaves the old output alone
    Given I write text "int main(void) {\n  double d;\n}\n" to "loop.c"
    And I write text "old" to "loop.asm"
    When I enter the shell command "mcc loop.c"
    Then the shell shows "loop.c:2: unsupported: double"
    And the file "loop.asm" holds text "old"
    And there is no file "loop.asm.tmp"

  Scenario: A source without main is reported
    Given I write text "int f(void) { return 1; }\n" to "nomain.c"
    When I enter the shell command "mcc nomain.c"
    Then the shell shows "nomain.c:1: no main function"

  Scenario: No argument prints the usage
    When I enter the shell command "mcc"
    Then the shell shows "usage: mcc [-g] [-i] [-overlay|-paged] [-segsize bytes] [-65c02] [-p place] file.c|file.i"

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
    And the shell shows "n 14 20"
    And the shell shows "n -3 -1 -3 1"
    And the shell shows "n 16 -4 51 -6 10"
    And the shell shows "n 0 0"
    And the shell shows "n 30000 0 0"
    And the shell shows "n 10 -5"

  Scenario: Comparison and logical operators give 0 or 1
    Given the root has the file "ops.c" from "examples/mcc/ops.c"
    When I enter the shell command "mcc ops.c"
    And I enter the shell command "./ops.asm"
    Then the shell shows "1 1 0 0 1"
    And the shell shows "0 1 1 1"
    And the shell shows "n 1 1 0 0 1"
    And the shell shows "n 0 1 1 1"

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

  Scenario: Compound assignment, increment, and the comma operator
    Given the root has the file "loops.c" from "examples/mcc/loops.c"
    When I enter the shell command "mcc loops.c"
    And I enter the shell command "./loops.asm"
    Then the shell shows "compound 15"
    And the shell shows "incr 5 7 7 5 5"
    And the shell shows "chain 6"
    And the shell shows "comma 3"

  Scenario: while, do while, for, break, and continue
    Given the root has the file "loops.c" from "examples/mcc/loops.c"
    When I enter the shell command "mcc loops.c"
    And I enter the shell command "./loops.asm"
    Then the shell shows "while 10"
    And the shell shows "do 10"
    And the shell shows "for 30"
    And the shell shows "skip 0 2 4"

  Scenario: Declarations in any block hide outer names
    Given the root has the file "loops.c" from "examples/mcc/loops.c"
    When I enter the shell command "mcc loops.c"
    And I enter the shell command "./loops.asm"
    Then the shell shows "inner 99"
    And the shell shows "outer 15"

  Scenario: Pointers, indexing, and sizeof
    Given the root has the file "pointers.c" from "examples/mcc/pointers.c"
    When I enter the shell command "mcc pointers.c"
    And I enter the shell command "./pointers.asm"
    Then the shell shows "swap 2 1"
    And the shell shows "index e o w"
    And the shell shows "length 5"
    And the shell shows "through 13 13"
    And the shell shows "wrap 0"
    And the shell shows "sizeof 2 1 2 2"
    And the shell shows "noeffect 2 4"

  Scenario: Pointer arithmetic scales and compares unsigned
    Given the root has the file "pointers.c" from "examples/mcc/pointers.c"
    When I enter the shell command "mcc pointers.c"
    And I enter the shell command "./pointers.asm"
    Then the shell shows "diff 3"
    And the shell shows "chars 2 l"
    And the shell shows "order 1 0"

  Scenario: switch with default, fall-through, break, and continue
    Given the root has the file "switch.c" from "examples/mcc/switch.c"
    When I enter the shell command "mcc switch.c"
    And I enter the shell command "./switch.asm"
    Then the shell shows "pick 10 20 0"
    And the shell shows "spill 3 2 4 0"
    And the shell shows "sign 1 2 0"
    And the shell shows "total 404"

  Scenario: Unsigned arithmetic and the wider integer types
    Given the root has the file "types.c" from "examples/mcc/types.c"
    When I enter the shell command "mcc types.c"
    And I enter the shell command "./types.asm"
    Then the shell shows "unsigned 40000 5714 5000"
    And the shell shows "compare 1 1"
    And the shell shows "long 100000 300007 493e7"
    And the shell shows "div 300 7"
    And the shell shows "neg -100000 1"
    And the shell shows "char 200 -56"
    And the shell shows "short -5 -10"

  Scenario: Casts, enum, typedef, and sizeof of the wider types
    Given the root has the file "types.c" from "examples/mcc/types.c"
    When I enter the shell command "mcc types.c"
    And I enter the shell command "./types.asm"
    Then the shell shows "cast 4464 65"
    And the shell shows "enum 0 5 6"
    And the shell shows "sizeof 4 2 1 4"
    And the shell shows "mix 4"

  Scenario: Globals, arrays, and initializers
    Given the root has the file "data.c" from "examples/mcc/data.c"
    When I enter the shell command "mcc data.c"
    And I enter the shell command "./data.asm"
    Then the shell shows "globals 7 0 mcc"
    And the shell shows "primes 28 11"
    And the shell shows "grid 6 2"
    And the shell shows "words alpha gamma 7"
    And the shell shows "local 20 30 0 ok"

  Scenario: A static local persists and sizeof sees whole arrays
    Given the root has the file "data.c" from "examples/mcc/data.c"
    When I enter the shell command "mcc data.c"
    And I enter the shell command "./data.asm"
    Then the shell shows "static 103 3"
    And the shell shows "after 15 sizeof 10 12"

  Scenario: Struct and union members, pointers, and assignment
    Given the root has the file "structs.c" from "examples/mcc/structs.c"
    When I enter the shell command "mcc structs.c"
    And I enter the shell command "./structs.asm"
    Then the shell shows "points 13 24 9 4"
    And the shell shows "origin 1 2"
    And the shell shows "rect 20 r 9"
    And the shell shows "union 52 18 2"

  Scenario: goto, labels, and computed case labels
    Given the root has the file "goto.c" from "examples/mcc/goto.c"
    When I enter the shell command "mcc goto.c"
    And I enter the shell command "./goto.asm"
    Then the shell shows "looped 3"
    And the shell shows "left at 4"
    And the shell shows "four"

  Scenario: Octal literals, escapes, and C89 literal types
    Given the root has the file "macros.c" from "examples/mcc/macros.c"
    When I enter the shell command "cpp macros.c > macros.i"
    And I enter the shell command "mcc macros.i"
    And I enter the shell command "./macros.asm"
    Then the shell shows "octal 511 13 A A"
    And the shell shows "literals 4 2 2 40000"

  Scenario: main receives every word of the line
    Given the root has the file "bin/c.c" from "examples/bin/cecho.c"
    When I enter the shell command "mcc bin/c.c"
    And I enter the shell command "c 1 2 3 4 5 6 7 8 9 10"
    Then the shell shows "11 1 2 3 4 5 6 7 8 9 10"
    When I enter the shell command "c 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1"
    Then the shell shows "\n127 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1\n/$ "

  Scenario: main receives argc and argv
    Given the root has the file "args.c" from "examples/mcc/args.c"
    When I enter the shell command "mcc args.c"
    And I enter the shell command "./args.asm one two"
    Then the shell shows "argc 3"
    And the shell shows "./args.asm"
    And the shell shows "one"
    And the shell shows "two"
    When I enter the shell command "./args.asm 'one  two' three"
    Then the shell shows "argc 3"
    And the shell shows "one  two"

  Scenario: string.h functions and field widths
    Given the root has the file "library.c" from "examples/mcc/library.c"
    When I enter the shell command "mcc library.c"
    And I enter the shell command "./library.asm"
    Then the shell shows "widths 0A 000A 300   -5|   ab|z|  A|ff|FF"
    And the shell shows "abcd 4 1 2 1"
    And the shell shows "none 1 1"
    And the shell shows "mem xyzx"
    And the shell shows "sprintf id-00FF 7"

  Scenario: The library works across pages
    Given I write the file "pages.c":
      """
      #include <stdio.h>
      #include <string.h>
      unsigned char a[700], b[700], c[700];
      unsigned sizes[] = {0, 1, 2, 255, 256, 257, 511, 512, 513, 600};
      int bad;
      void check(int ok, char *what, unsigned n, unsigned at) {
        if (!ok) { ++bad; printf("%s %u %u\n", what, n, at); }
      }
      void copies(unsigned n, unsigned at) {
        unsigned i;
        for (i = 0; i < 700; ++i) { a[i] = i % 251 + 1; b[i] = 0; }
        check(memcpy(b + at, a + 3, n) == b + at, "returns", n, at);
        for (i = 0; i < 700; ++i)
          if (b[i] != (i >= at && i < at + n ? a[i - at + 3] : 0)) break;
        check(i == 700, "memcpy", n, at);
        check(memcmp(b + at, a + 3, n) == 0, "memcmp", n, at);
        if (n) {
          b[at + n - 1] ^= 255;
          check(memcmp(b + at, a + 3, n) != 0, "memcmp", n, at);
          b[at + n - 1] = 254;
          check(memchr(b + at, 254, n) == b + at + n - 1, "memchr", n, at);
          check(memchr(b + at, 254, n - 1) == 0, "memchr", n, at);
        }
        memset(b, 7, 700);
        memset(b + at, 9, n);
        for (i = 0; i < 700; ++i)
          if (b[i] != (i >= at && i < at + n ? 9 : 7)) break;
        check(i == 700, "memset", n, at);
        memset(c, 0, 700);
        b[at + n] = 0;
        check(strlen((char *)b + at) == n, "strlen", n, at);
        check(strcpy((char *)c + 5, (char *)b + at) == (char *)c + 5, "strcpy", n, at);
        check(strcmp((char *)c + 5, (char *)b + at) == 0, "strcmp", n, at);
        c[5 + n] = 1;
        check(strcmp((char *)c + 5, (char *)b + at) > 0, "strcmp", n, at);
        c[5 + n] = 0;
        strcat((char *)c + 5, "end");
        check(strcmp((char *)c + 5 + n, "end") == 0, "strcat", n, at);
      }
      void files(unsigned n) {
        FILE *f = fopen("t.bin", "w");
        unsigned got = 0, want;
        unsigned i;
        for (i = 0; i < 700; ++i) a[i] = i % 251 + 1;
        fwrite(a, 1, 700, f);
        fclose(f);
        f = fopen("t.bin", "r");
        memset(b, 0, 700);
        while (got < 700) {
          want = 700 - got < n ? 700 - got : n;
          if (fread(b + got, 1, n, f) != want) break;
          got += want;
        }
        check(got == 700 && memcmp(a, b, 700) == 0, "fread", n, got);
        check(fread(c, 1, 1, f) == 0, "end", n, got);
        fclose(f);
      }
      int main(void) {
        int i;
        for (i = 0; i < 10; ++i) { copies(sizes[i], 0); copies(sizes[i], 77); }
        for (i = 1; i < 10; ++i) files(sizes[i]);
        files(3);
        check(strcspn("abc;d", "\";'") == 3 && strcspn("", "x") == 0 && strcspn("ab", "") == 2, "strcspn", 0, 0);
        printf("pages %d\n", bad);
        return 0;
      }
      """
    When I enter the shell command "mcc pages.c"
    And I enter the shell command "./pages.asm"
    Then the shell shows "./pages.asm\npages 0\n"

  Scenario: Lines, numbers and parts of strings
    Given I write the file "lines.c":
      """
      #include <stdio.h>
      #include <stdlib.h>
      #include <string.h>
      int main(void) {
        char s[8];
        FILE *f = fopen("t.txt", "w");
        fputs("one\ntwo and more\n\nend", f);
        fclose(f);
        f = fopen("t.txt", "r");
        while (fgets(s, 8, f)) printf("[%s]", s);
        printf(" %d %d\n", fgets(s, 8, f) == 0, fgetc(f) == EOF);
        fclose(f);
        f = fopen("t.txt", "r");
        printf("get %c%c %d\n", fgetc(f), getc(f), fgets(s, 1, f) == s && !*s);
        printf("atoi %d %d %d %d\n", atoi("42x"), atoi(" \t-321"), atoi("+7"), atoi("-32768"));
        memset(s, 'x', 7); s[7] = 0;
        strncpy(s, "abc", 5);
        printf("ncpy %s %c%c\n", s, s[5], s[6]);
        strncpy(s, "abcdef", 2);
        printf("ncpy %s\n", s);
        printf("ncmp %d %d %d %d\n", strncmp("abc", "abd", 2), strncmp("abc", "abd", 3) < 0, strncmp("a", "a", 9), strncmp("b", "a", 0));
        printf("rchr %s %d %d\n", strrchr("a/b/c", '/'), strrchr("abc", 'x') == 0, (int)strlen(strrchr("abc", 0)));
        fprintf(stdout, "out %d\n", 5);
        return 0;
      }
      """
    When I enter the shell command "cpp lines.c > lines.i"
    And I enter the shell command "mcc lines.i"
    And I enter the shell command "./lines.asm"
    Then the shell shows "[one\n][two and][ more\n][\n][end] 1 1\n"
    And the shell shows "get on 1\n"
    And the shell shows "atoi 42 -321 7 -32768\n"
    And the shell shows "ncpy abc xx\nncpy abc\n"
    And the shell shows "ncmp 0 1 0 0\n"
    And the shell shows "rchr /c 1 0\n"
    And the shell shows "out 5\n"

  Scenario: stdin, stdout and stderr follow redirects
    Given I write the file "std.c":
      """
      #include <stdio.h>
      int main(void) {
        char s[40];
        int n = 0;
        while (fgets(s, 40, stdin)) fprintf(stdout, "%d %s", ++n, s);
        fputs("done\n", stderr);
        fclose(stdout);
        return n;
      }
      """
    And I write text "first\nsecond\n" to "in.txt"
    When I enter the shell command "cpp std.c > std.i"
    And I enter the shell command "mcc std.i"
    And I enter the shell command "cat in.txt | ./std.asm > out.txt"
    Then the file "out.txt" holds text "1 first\n2 second\n"
    And the shell shows "\ndone\n/$ "

  Scenario: malloc, calloc and free
    Given I write the file "heap.c":
      """
      #include <stdio.h>
      #include <stdlib.h>
      #define N 20
      unsigned char *p[N];
      unsigned size[N], seed = 1;
      unsigned rnd(void) { seed = seed * 25173 + 13849; return seed >> 4; }
      int main(void) {
        unsigned i, k, turn, bad = 0, got = 0;
        unsigned char *q, *all;
        all = malloc(20000);
        free(all);
        for (turn = 0; turn < 400; ++turn) {
          i = rnd() % N;
          if (p[i]) {
            for (k = 0; k < size[i]; ++k) if (p[i][k] != i + 1) ++bad;
            free(p[i]);
            p[i] = 0;
          } else {
            size[i] = rnd() % (turn & 1 ? 40 : 700);
            q = p[i] = turn & 2 ? calloc(size[i], 1) : malloc(size[i]);
            if (!q) { ++bad; continue; }
            ++got;
            for (k = 0; k < size[i]; ++k) { if ((turn & 2) && q[k]) ++bad; q[k] = i + 1; }
          }
        }
        for (i = 0; i < N; ++i) free(p[i]);
        printf("heap %u %d\n", bad, got > 150);
        printf("again %d\n", malloc(20000) == all);
        printf("none %d %d %d\n", malloc(60000) == 0, malloc(65535) == 0, calloc(300, 300) == 0);
        q = calloc(100, 7);
        for (k = i = 0; k < 700; ++k) i += q[k];
        printf("zero %d\n", i);
        free(0);
        return 0;
      }
      """
    When I enter the shell command "cpp heap.c > heap.i"
    And I enter the shell command "mcc heap.i"
    And I enter the shell command "./heap.asm"
    Then the shell shows "heap 0 1\nagain 1\nnone 1 1 1\nzero 0\n"

  Scenario: Files can be written, read back, renamed, and removed
    Given the root has the file "library.c" from "examples/mcc/library.c"
    When I enter the shell command "mcc library.c"
    And I enter the shell command "./library.asm"
    Then the shell shows "read 9 [n=42"
    And the shell shows "two!]"
    And the shell shows "renamed 1"
    And the shell shows "removed 0"
    And the shell shows "missing 1"
    And there is no file "out.txt"
    And there is no file "new.txt"

  Scenario: The memory manager and exit
    Given the root has the file "library.c" from "examples/mcc/library.c"
    When I enter the shell command "mcc library.c"
    And I enter the shell command "./library.asm"
    Then the shell shows "bank bank"
    And the shell shows "before exit"
    And the shell does not show "after exit"

  Scenario: A program may have 150 functions
    Given the root has the file "many.c" from "examples/mcc/many.c"
    When I enter the shell command "mcc many.c"
    And I enter the shell command "./many.asm"
    Then the shell shows "sum 11175"

  Scenario: mcc compiles its own source
    Given the root has the compiler source under "stage"
    When I enter the shell command "cpp stage/bin/mcc.c > stage/mcc.i"
    And I enter the shell command "mcc -overlay stage/mcc.i"
    Then the shell does not show ".c:"
    And there is a file "stage/mcc.asm"
    When I enter the shell command "cpp stage/bin/mcg65.c > stage/mcg65.i"
    And I enter the shell command "mcc -overlay stage/mcg65.i"
    Then the shell does not show ".c:"
    And there is a file "stage/mcg65.asm"

  Scenario: Generated code uses fused helpers
    Given I write the file "fused.c":
      """
      #include <stdio.h>
      struct s { int a, b; };
      struct s g;
      int f(struct s* p, int v) {
        p->b = v + 5;
        return p->b + v;
      }
      int main(void) {
        printf("fused %d %d\n", f(&g, 7), 200 * 3 + 1);
        return 0;
      }
      """
    When I enter the shell command "mcc fused.c"
    And I enter the shell command "./fused.asm"
    Then the shell shows "fused 19 601"
    And the file "fused.asm" contains "JSR MCADDC"
    And the file "fused.asm" contains "JSR MCPSW"
    And the file "fused.asm" contains "JSR MCPLW"
    And the file "fused.asm" contains "JSR MCADDD"
    And the file "fused.asm" does not contain "JSR MCMUL"

  Scenario: Calls across overlay segments
    Given the root has the file "many.c" from "examples/mcc/many.c"
    When I enter the shell command "mcc -overlay -segsize 2000 many.c"
    And I enter the shell command "./many.asm"
    Then the shell shows "sum 11175"
    And the file "many.asm" contains ".overlay 1"

  Scenario Outline: Segments that stay in the image file
    Given the root has the file "many.c" from "examples/mcc/many.c"
    When I enter the shell command "mcc <options> many.c"
    And I enter the shell command "./many.asm"
    Then the shell shows "sum 11175"
    And the file "many.asm" contains ".overlay <segment>"
    And the file "many.asm" contains "ovfile.asm"

    Examples:
      | options                | segment |
      | -overlay -segsize 400  | 0       |
      | -overlay -segsize 400  | 6       |
      | -paged -segsize 400    | 6       |
      | -paged                 | 6       |

  Scenario: A paged program has nothing in the banks
    Given the root has the file "many.c" from "examples/mcc/many.c"
    When I enter the shell command "mcc -paged many.c"
    Then the file "many.asm" does not contain ".overlay 0"

  Scenario: Too many segments
    Given the root has the file "many.c" from "examples/mcc/many.c"
    When I enter the shell command "mcc -overlay -segsize 1 many.c"
    Then the shell shows "program needs more than 32 overlay segments"
    And there is no file "many.asm"

  Scenario: As many functions and globals as mcc takes
    Given I write a C file of 254 functions and 254 globals to "full.c"
    When I enter the shell command "mcc full.c"
    And I enter the shell command "./full.asm"
    Then memory $BAF0 is $4D

  Scenario Outline: One <what> too many
    Given I write a C file of <functions> functions and <globals> globals to "over.c"
    When I enter the shell command "mcc over.c"
    Then the shell shows "too many <what>s"
    And there is no file "over.asm"

    Examples:
      | what     | functions | globals |
      | function | 255       | 254     |
      | global   | 254       | 255     |

  Scenario: A function larger than the overlay window
    Given I write a C function of 4000 statements to "big.c"
    When I enter the shell command "mcc -overlay big.c"
    Then the shell shows "function too large for an overlay: main"
    And there is no file "big.asm"

  Scenario: A failed load leaves the overlays alone
    Given I write text "  .overlay 0\n  NOP\n  * = $0800\n  NOP\n" to "fw.asm"
    When I enter the shell command "./fw.asm"
    Then the shell shows "writes firmware"

  Scenario: A program without stdio may write the first global
    Given I write text "int g;\nint main(void) {\n  g = 1;\n  return g - 1;\n}\n" to "noio.c"
    When I enter the shell command "mcc noio.c"
    And I enter the shell command "./noio.asm"
    Then the shell does not show "stopped"
    And the file "noio.asm" contains "MCFCLOSEALL:\n  RTS\n"

  Scenario: Places in globals are constants
    Given I write the file "places.c":
      """
      #include <stdio.h>
      struct point { char tag; int x, y[3]; };
      int a[5] = { 10, 11, 12, 13, 14 };
      int grid[2][3] = { 1, 2, 3, 4, 5, 6 };
      struct point pts[2] = { { 'a', 1, { 2, 3, 4 } }, { 'b', 5, { 6, 7, 8 } } };
      struct point one = { 'c', 20, { 21, 22, 23 } };
      enum { LAST = 4 };
      int* p = &a[2];
      int* q = a + 1 * 2 + 1;
      int* end = &a[LAST + 1] - 1;
      int* const list[3] = { a, &a[1], a + LAST - 1 };
      int (*row)[3] = grid + 1;
      int* cell = &grid[1][1];
      int* inner = grid[1];
      int* member = &pts[1].y[2];
      int* array = one.y + 1;
      struct point* next = &one + 1;
      char* back = &one.tag;
      int main(void) {
        static int* mine = &a[3];
        printf("%d %d %d %d\n", *p, *q, *end, *mine);
        printf("%d %d %d\n", *list[0], *list[1], *list[2]);
        printf("%d %d %d\n", (*row)[2], *cell, *inner);
        printf("%d %d %d %c\n", *member, *array, next == &one + 1, *back);
        return 0;
      }
      """
    When I enter the shell command "mcc places.c"
    And I enter the shell command "./places.asm"
    Then the shell shows "12 13 14 13\n10 11 13\n6 5 4\n8 22 1 c\n"

  Scenario: A value that is cut gives a warning
    Given I write the file "cut.c":
      """
      #include <stdio.h>
      unsigned char c = 300;
      unsigned char list[4] = { 1, 262,
        -1, (char)300 };
      int n = 70000;
      signed char s = -128;
      unsigned u = 65535, v = -1;
      int main(void) {
        unsigned char d = 511;
        char ok = 255, low = -128;
        char arr[2] = { 256, 7 };
        printf("%d %d %d %d\n", c, list[1], n, d);
        return ok + low + arr[0] + arr[1] + s + (u == v) - 256 - 7;
      }
      """
    When I enter the shell command "mcc cut.c"
    Then the shell shows "cut.c:2: warning: 300 does not fit\ncut.c:3: warning: 262 does not fit\ncut.c:5: warning: 70000 does not fit\ncut.c:9: warning: 511 does not fit\ncut.c:11: warning: 256 does not fit\n/$ "
    When I enter the shell command "./cut.asm"
    Then the shell shows "44 6 4464 255\n"

  Scenario: The address of a fixed register is a constant
    Given I write the file "regs.c":
      """
      #include <stdio.h>
      static volatile unsigned char* const reg[2] = {
        &(*(volatile unsigned char*)0x0900), &*(volatile unsigned char*)0x0910
      };
      unsigned next = (unsigned)&(*(unsigned char*)0x0920) + 1;
      int main(void) {
        printf("%x %x %x\n", (unsigned)reg[0], (unsigned)reg[1], next);
        return 0;
      }
      """
    When I enter the shell command "mcc regs.c"
    And I enter the shell command "./regs.asm"
    Then the shell shows "900 910 921"

  Scenario: A function of nine parameters
    Given I write the file "nine.c":
      """
      #include <stdio.h>
      int nine(char a, int b, int c, char d, int e, int f, int g, char h, char i) {
        return a + b * 2 + c * 3 + d * 4 + e * 5 + f * 6 + g * 7 + h * 8 + i * 9;
      }
      int main(void) {
        printf("nine %d\n", nine(1, 2, 3, 4, 5, 6, 7, 8, 9));
        return 0;
      }
      """
    When I enter the shell command "mcc nine.c"
    And I enter the shell command "./nine.asm"
    Then the shell shows "nine 285"

  Scenario: Static locals with long names stay apart
    Given I write the file "long.c":
      """
      #include <stdio.h>
      int draw_mountains(void) {
        static int height_one = 1, height_two = 2;
        static int height_sum;
        height_sum += height_one * 10 + height_two;
        return height_sum;
      }
      int main(void) {
        draw_mountains();
        printf("tall %d\n", draw_mountains());
        return 0;
      }
      """
    When I enter the shell command "mcc long.c"
    And I enter the shell command "./long.asm"
    Then the shell shows "tall 24"

  Scenario: The kernal bindings from mini-C
    Given the root has the file "kernal.c" from "crates/cc/testdata/kernal.c"
    When I enter the shell command "cpp kernal.c > kernal.i"
    And I enter the shell command "mcc kernal.i"
    And I enter the shell command "./kernal.asm"
    Then the shell shows "120000 -120000 300 1 31"
    And bank 2 offset $190A is $05
    And memory $0028 is $00

  Scenario: Keys and .wav files from mini-C
    Given the file "tone.wav" is a 2000 Hz tone of 200 ms
    And I write the file "keys.c":
      """
      #include <stdio.h>
      #include <six.h>
      int main(void) {
        int c = k_rdkey();
        printf("key %x wav %d", c & 0x7F, k_wavplay("none.wav"));
        printf(" %d", k_wavplay("tone.wav"));
        printf(" %d", (SMPCTL & SMPBUSY) != 0);
        k_wavstop();
        printf(" %d\n", (SMPCTL & SMPBUSY) != 0);
        return 0;
      }
      """
    When I enter the shell command "cpp keys.c > keys.i"
    And I enter the shell command "mcc keys.i"
    And I enter the shell command "./keys.asm" and type "q"
    Then the shell shows "key 71 wav 2 0 1 0"

  Scenario: Operators with a constant on the right
    Given I write the file "consts.c":
      """
      #include <stdio.h>
      struct seven { char c[7]; };
      struct seven many[4];
      char bytes[4];
      int x = 5;
      int cmp(int v) {
        return (v == 9) + (v != 9) * 2 + (v < 9) * 4 + (v > 9) * 8 + (v <= 9) * 16 + (v >= 9) * 32;
      }
      int main(void) {
        struct seven* p = many;
        int n = 300;
        signed char s;
        long big;
        printf("comma %d %d %d\n", 10 + (x++, 3), 10 - (x++, 3), x);
        printf("cmp %d %d %d %d %d\n", cmp(9), cmp(8), cmp(-3), cmp(265), cmp(-32768));
        printf("ops %d %d %d %d %d\n", n + 255, n - 45, n & 44, n | 3, n * 7);
        printf("wrap %d %d\n", -1 + 1 * n, (n - 255) - 46);
        ++p;
        p += 2;
        printf("step %d %d\n", (char*)p - (char*)many, p - many);
        *(bytes + 1) = 7;
        bytes[2] = 200;
        s = -2;
        *(char*)&n = 9;
        printf("store %d %d %d %d %d\n", bytes[0], bytes[1], bytes[2], s, n);
        big = 70000;
        printf("left %d %d %d %d\\n", 1000 - n, 1000 / n, 1000 % n, 1 << (n & 3));
        printf("less %d %d %d %d\\n", 5 < n, 5 > n, 5 <= n, 5 >= n);
        printf("long %ld %ld %ld %ld\\n", 5 - big, 200000 / big, 2 * big, 1 + big);
        printf("fold %u %d %d %d\\n", 200 * 320u + 5, (3 - 5) * 7, -1 < 1u, 7 / 2 - (9 >> 1));
        return (n + 1) * 2 - 2 * (n + 1);
      }
      """
    When I enter the shell command "mcc consts.c"
    And I enter the shell command "./consts.asm"
    Then the shell shows "comma 13 7 7"
    And the shell shows "cmp 49 22 22 42 22"
    And the shell shows "ops 555 255 44 303 2100"
    And the shell shows "wrap 299 -1"
    And the shell shows "step 21 3"
    And the shell shows "store 0 7 200 -2 265"
    And the shell shows "left 735 3 205 2"
    And the shell shows "less 1 0 1 0"
    And the shell shows "long -69995 2 140000 70001"
    And the shell shows "fold 64005 -14 0 -1"

  Scenario Outline: A statement or operand that cannot work is reported
    Given I write text "<source>" to "bad.c"
    When I enter the shell command "mcc bad.c"
    Then the shell shows "<message>"
    And there is no file "bad.asm"

    Examples:
      | source                                                   | message                                      |
      | int main(void) {\n  3 = 1;\n}\n                            | bad.c:2: invalid assignment                  |
      | int main(void) {\n  int v;\n  *v = 1;\n}\n                | bad.c:3: not a pointer                       |
      | int main(void) {\n  { int y; }\n  y = 1;\n}\n             | bad.c:3: undeclared: y                       |
      | int main(void) {\n  break;\n}\n                           | bad.c:2: break outside a loop or switch      |
      | int main(void) {\n  continue;\n}\n                        | bad.c:2: continue outside a loop             |
      | int main(void) {\n  switch (1) { case 1: case 1: }\n}\n   | bad.c:2: duplicate case                      |
      | int main(void) {\n  switch (1) { default: default: }\n}\n | bad.c:2: duplicate default                   |
      | int main(void) {\n  case 1: ;\n}\n                        | bad.c:2: case outside a switch               |
      | int main(void) {\n  int x;\n  int x;\n}\n                 | bad.c:3: duplicate name: x                   |
      | int main(void) {\n  long long x;\n}\n                 | bad.c:2: unsupported: long long            |
      | int main(void) {\n  double d;\n}\n                    | bad.c:2: unsupported: double                 |
      | struct s { int a; };\nint f(struct s v) { return 1; }\nint main(void) {\n  return f(3);\n}\n | bad.c:4: incompatible types |
      | int main(void) {\n  goto nowhere;\n}\n                  | bad.c:3: undefined label: nowhere            |
      | int f(int a) { return a; }\nint main(void) {\n  int (*p)(int) = f;\n  return p();\n}\n | bad.c:4: wrong number of arguments to a pointer |
      | int f(int a) { int a; return a; }\nint main(void) { return 0; }\n | bad.c:1: duplicate name: a |
      | int main(void) {\n  int x = 1;\n  return x();\n}\n | bad.c:3: not a function |
      | int x = 1;\nint x = 2;\nint main(void) { return 0; }\n | bad.c:2: redefined: x |
      | int x;\nlong x;\nint main(void) { return 0; }\n | bad.c:2: conflicting declaration of x |
      | int f(void)(int);\nint main(void) { return 0; }\n | bad.c:1: a function cannot return that type |
      | int f(int a) { return a; }\nint main(void) {\n  f = 0;\n  return 0;\n}\n | bad.c:3: invalid assignment |
      | extern int ghost;\nint main(void) {\n  return ghost;\n}\n   | bad.c:5: undefined: ghost                    |
      | int main(void) {\n  int n;\n  switch (1) { case n: ; }\n}\n | bad.c:3: not a constant                 |
      | int f(int a, int b, int c, int d, int e, int f, int g, int h, int i, int j);\n | bad.c:1: too many parameters |
      | int a[2];\nint i;\nint* p = &a[i];\nint main(void) { return 0; }\n | bad.c:3: not a constant |
      | int* q;\nint* p = q + 1;\nint main(void) { return 0; }\n | bad.c:2: not a constant |
      | struct s { int a; } v;\nint* p = &v.b;\nint main(void) { return 0; }\n | bad.c:2: no such member: b |
      | int n;\nint* p = &(n + 1);\nint main(void) { return 0; }\n | bad.c:2: not a constant                 |
      | int main(void) {\n  int big[600];\n}\n                  | bad.c:2: too many variables for one function |
      | int huge[30000];\nint main(void) { return 0; }\n          | bad.c:1: program too large                   |
      | struct s { int a; };\nint main(void) {\n  struct s v;\n  return v.zz;\n}\n | bad.c:4: no such member: zz |
      | int main(void) {\n  x: ;\n  x: ;\n}\n                    | bad.c:3: duplicate label: x                  |

  Scenario Outline: The exit status of a program is what main returns
    Given the root has the sample program "echo"
    And I write text "<source>" to "s.c"
    When I enter the shell command "mcc s.c"
    And I enter the shell command "./s.asm"
    And I enter the shell command "echo status $?"
    Then the shell shows "status <status>\n"

    Examples:
      | source                                                             | status |
      | int main(void) { return 7; }\n                                     | 7      |
      | int f(void) { return 9; }\nint main(void) { f(); }\n               | 0      |
      | #include <stdlib.h>\nint main(void) { exit(3); return 4; }\n       | 3      |
      | int g(void) { return 5; }\nint main(void) { if (g()) return 6; }\n | 6      |

  Scenario: The arms of a conditional have one type
    Given I write the file "arms.c":
      """
      #include <stdio.h>
      int main(void) {
        char v = 1;
        char z = 0;
        int n = -2;
        unsigned u = 65535;
        int i = 7;
        int *p = &i;
        printf("first %ld %ld\n", v ? 65536L : v, z ? 65536L : v);
        printf("second %ld %ld\n", v ? v : 65536L, z ? v : 65536L);
        printf("sign %ld %ld\n", v ? n : 5L, v ? u : 5L);
        printf("chain %ld\n", z ? v : v ? n : 65536L);
        printf("size %d %d\n", (int)sizeof(v ? 1L : v), (int)sizeof(v ? v : z));
        printf("pointer %d %d\n", *(v ? p : 0), *(z ? 0 : p));
        return 0;
      }
      """
    When I enter the shell command "mcc arms.c"
    And I enter the shell command "./arms.asm"
    Then the shell shows "first 65536 1\n"
    And the shell shows "second 1 65536\n"
    And the shell shows "sign -2 65535\n"
    And the shell shows "chain -2\n"
    And the shell shows "size 4 2\n"
    And the shell shows "pointer 7 7\n"

  Scenario: A shift has the type of its left side
    Given I write the file "shift.c":
      """
      #include <stdio.h>
      int main(void) {
        long n = 12;
        int one = 13;
        printf("constant %ld %d\n", 0L + (13 << n), (int)sizeof(13 << n));
        printf("variable %ld %d\n", 0L + (one << n), (int)sizeof(one << n));
        printf("unsigned %lu\n", 0UL + (40000U >> (n - 12)));
        return 0;
      }
      """
    When I enter the shell command "mcc shift.c"
    And I enter the shell command "./shift.asm"
    Then the shell shows "constant -12288 2\n"
    And the shell shows "variable -12288 2\n"
    And the shell shows "unsigned 40000\n"

  Scenario Outline: Function pointers
    Given I write the file "fptr.c":
      """
      #include <stdio.h>
      typedef long op(long, int);
      long add(long a, int b) { return a + b; }
      long sub(long a, int b) { return a - b; }
      op *choose(int n), *last;
      long (*ops[2])(long, int) = {add, &sub};
      struct key { char c; void (*run)(char *s, unsigned char n); } keys[2];
      void show(char *s, unsigned char n) { printf("%s %d\n", s, n); }
      op *choose(int n) { return n ? sub : add; }
      int twice(int f(int), int x) { return (*f)(f(x)); }
      int inc(int x) { return x + 1; }
      int none() { return 7; }
      int (*say)(const char *, ...) = printf;
      int main(void) {
        int (*any)() = none;
        printf("table %ld %ld\n", ops[0](70000, 5), (*ops[1])(70000, 5));
        printf("chosen %ld %ld\n", choose(0)(1, 2), choose(1)(1, 2));
        printf("twice %d\n", twice(inc, 5));
        printf("none %d\n", any());
        any = inc;
        printf("any %d\n", any(8));
        keys[1].run = show;
        keys[1].run("member", 257);
        last = add;
        printf("same %d %d %d\n", last == ops[0], last == ops[1], last != 0);
        say("said %d %s\n", 3, "times");
        return 0;
      }
      """
    When I enter the shell command "<mcc> fptr.c"
    And I enter the shell command "./fptr.asm"
    Then the shell shows "table 70005 69995\n"
    And the shell shows "chosen 3 -1\n"
    And the shell shows "twice 7\n"
    And the shell shows "none 7\n"
    And the shell shows "any 9\n"
    And the shell shows "member 1\n"
    And the shell shows "same 1 0 1\n"
    And the shell shows "said 3 times\n"

    Examples:
      | mcc                     |
      | mcc                     |
      | mcc -overlay -segsize 1 |
      | mcc -paged -segsize 1   |

  Scenario: Names end with their block
    Given I write the file "scope.c":
      """
      #include <stdio.h>
      struct T { int x; };
      typedef int num;
      enum { A = 1 };
      static struct { int n; } hidden = {3};
      int size(void) {
        struct T { char y; };
        typedef char num;
        enum { A = 5 };
        return 100 * sizeof(struct T) + 10 * sizeof(num) + A;
      }
      int twice(int);
      int main(void) {
        int k = 0;
        printf("inner %d\n", size());
        printf("outer %d\n", 100 * (int)sizeof(struct T) + 10 * (int)sizeof(num) + A);
        {
          int num = 4;
          int twice(int);
          num = twice(num);
          printf("hides %d\n", num);
        }
        goto num;
        k = 9;
      num:
        printf("label %d %d\n", k, hidden.n);
        return 0;
      }
      int twice(int n) { return n + n; }
      """
    When I enter the shell command "mcc scope.c"
    And I enter the shell command "./scope.asm"
    Then the shell shows "inner 115\n"
    And the shell shows "outer 221\n"
    And the shell shows "hides 8\n"
    And the shell shows "label 0 3\n"

  Scenario: Lists without inner braces, and strings side by side
    Given I write the file "lists.c":
      """
      #include <stdio.h>
      struct { char c[2]; int n; } a[] = {1, 2, 300, {{4}, 500}, {5, 6, 600},};
      char *s = "abc"
                "def" "g";
      int x;
      int x = 3;
      int x;
      extern int nobody;
      int f(), g(int), v = 5;
      int f(int n) { return g(n) + v; }
      int g(int n) { return n * 2; }
      int main(void) {
        int m[2][2] = {1, 2, 3, 4};
        int (*row)[2] = m;
        printf("lists %d %d %d %d\n", (int)(sizeof a / sizeof a[0]), a[0].n, a[1].c[1] + a[1].n, a[2].c[1]);
        printf("row %d %d\n", row[1][0], (*row)[1]);
        printf("string %s %d\n", s, (int)sizeof("ab" "c"));
        printf("again %d %d\n", x, f(1));
        return 0;
      }
      """
    When I enter the shell command "mcc lists.c"
    And I enter the shell command "./lists.asm"
    Then the shell shows "lists 3 300 500 6\n"
    And the shell shows "row 3 2\n"
    And the shell shows "string abcdefg 4\n"
    And the shell shows "again 3 7\n"

  Scenario: Deep expressions and statements
    Given I write the file "deep.c":
      """
      #include <stdio.h>
      int f(int a) { return a + 1; }
      int main(void) {
        int x = 1;
        x = (1+(1+(1+(1+(1+(1+(1+(1+x))))))));
        x = f(f(f(f(f(f(f(f(x))))))));
        if (x) if (x) if (x) if (x) if (x) if (x) if (x) if (x) printf("deep %d\n", x);
        return 0;
      }
      """
    When I enter the shell command "mcc deep.c"
    And I enter the shell command "./deep.asm"
    Then the shell shows "deep 17\n"

  Scenario Outline: What is nested too deeply is an error
    Given I write text "int f(int a) { return a; }\nint main(void) {\n  int x = 1;\n  <deep>\n}\n" to "deep.c"
    When I enter the shell command "mcc deep.c"
    Then the shell shows "deep.c:4: nested too deeply"
    And there is no file "deep.asm"

    Examples:
      | deep |
      | return (((((((((((((((((((((x)))))))))))))))))))));                  |
      | return f(f(f(f(f(f(f(f(f(f(f(f(f(f(f(f(f(f(f(f(x))))))))))))))))))));  |
      | {{{{{{{{{{{{{{{{{{{{{{{{{{{{{{{{{{{{{{{{{{{{{{{{{{{{{{{{{{{{{{{{{{{{ |

  Scenario: A header that is included again changes nothing
    Given I write the file "own.h":
      """
      #include <stdio.h>
      static FILE* log;
      """
    And I write the file "t.c":
      """
      #include <stdio.h>
      #include "own.h"
      #include <stdio.h>
      int main(void) { puts("once"); return log != NULL; }
      """
    When I enter the shell command "cpp t.c > t.i"
    And I enter the shell command "mcc t.i"
    And I enter the shell command "./t.asm"
    Then the shell shows "once"

  Scenario: A string with a NUL inside leaves the others alone
    Given I write the file "t.c":
      """
      #include <stdio.h>
      int main(void) {
        char* s = "a\0b\x00";
        puts("first");
        printf("%s %c %s\n", s, s[2], "last");
        return 0;
      }
      """
    When I enter the shell command "cpp t.c > t.i"
    And I enter the shell command "mcc t.i"
    And I enter the shell command "./t.asm"
    Then the shell shows "first\na b last"

  Scenario: The variables and types stand in the assembly on request
    Given I write the file "t.c":
      """
      struct node { char tag; struct node* next; int v[3]; };
      union num { long l; signed char c; };
      struct node first;
      static unsigned n = 5;
      extern int errno;
      int add(char a, long b)
      {
        static int calls;
        int sum = a;
        {
          char big[100];
          union num sum, *p = &sum;
          big[0] = 1; p->l = b;
        }
        for (int i = 0; i < 2; ++i) ++calls;
        return sum;
      }
      int main(void)
      {
        void (*f)(void) = 0;
        struct { unsigned long x; } s;
        s.x = 1;
        return add(1, 2L) + (f == 0);
      }
      """
    When I enter the shell command "cpp t.c > t.i"
    And I enter the shell command "mcc -g t.i"
    Then the file "t.asm" contains ";@s 7 node 0\n;@s 7 node 9\n;@m 0 tag c 0\n;@m 0 next *{7} 1\n;@m 0 v [3]i 3\n"
    And the file "t.asm" contains " num 4\n;@m 0 l l 0\n;@m 0 c a 0\n"
    And the file "t.asm" contains ";@e 0\n;@7 t.c\n;@p 0 a c 6\n;@p 1 b l 2\nF_add:\n"
    And the file "t.asm" contains ";@v 2 calls i "
    And the file "t.asm" contains ";@l 3 sum i 0\n"
    And the file "t.asm" contains ";@b 4 big [100]c 100\n"
    And the file "t.asm" contains ";@l 5 sum {"
    And the file "t.asm" contains ";@l 6 p *{"
    And the file "t.asm" contains ";@e 4\n"
    And the file "t.asm" contains ";@l 4 i i "
    And the file "t.asm" contains " f *fv "
    And the file "t.asm" contains ";@m 0 x m 0\n"
    And the file "t.asm" contains ";@g 0 first {7} 0\n"
    And the file "t.asm" contains ";@g 0 n u 0\n"
    Given the root has the file "bin/asm" from "examples/bin/asm"
    When I enter the shell command "asm -o with t.asm"
    And I enter the shell command "mcc t.i"
    Then the file "t.asm" does not contain ";@"
    When I enter the shell command "asm -o without t.asm"
    Then the file "with" is the same as "without"

  Scenario: A declaration with a value has a line
    Given I write text "int f(void);\nint main(void)\n{\n  int b;\n  int a = f();\n  b = a;\n  return b;\n}\n" to "t.c"
    When I enter the shell command "cpp t.c > t.i"
    And I enter the shell command "mcc -g t.i"
    Then the file "t.asm" contains ";@5 t.c\n;@l 1 a i 2\n  LDA #$00\n  JSR F_f"

  Scenario: The lines of the source stand in the assembly on request
    Given I write the file "t.c":
      """
      #include "own.h"
      int main(void)
      {
        while (n)
          --n;
        return one();
      }
      """
    And I write text "int n;\nint one(void) { return 1; }\n" to "own.h"
    When I enter the shell command "cpp t.c > t.i"
    And I enter the shell command "mcc -g t.i"
    Then the file "t.asm" contains ";@2 own.h\nF_one:\n"
    And the file "t.asm" contains ";@4 t.c\nL_"
    And the file "t.asm" contains ";@5 t.c\n"
    And the file "t.asm" contains ";@3 t.c\nF_main:\n"
    And the file "t.asm" contains ";@7 t.c\n  LDA #$00\n"
    Given the root has the file "bin/asm" from "examples/bin/asm"
    When I enter the shell command "asm -o with t.asm"
    And I enter the shell command "mcc t.i"
    Then the file "t.asm" does not contain ";@"
    When I enter the shell command "asm -o without t.asm"
    Then the file "with" is the same as "without"
