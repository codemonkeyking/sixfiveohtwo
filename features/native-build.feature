Feature: Native build (ADR 0100)

  With native build on, the shell runs a .asm or .c file by building it with
  run, cc and asm inside the machine, and cc is the compiler driver.

  Background:
    Given a reset processor
    And a file workspace

  Scenario: An assembly program runs through run and cc
    Given I write the file "bin/hello.asm":
      """
      * = $0A00
        LDA #$48
        JSR $FFD2
        RTS
      """
    And native build is on with the toolchain installed
    When I enter the shell command "hello"
    Then the shell shows "H"
    And the shell shows "run -l /bin/hello.asm\n1/1 asm hello.asm 6 bytes\nhello\n"
    And the file "bin/hello.img" holds the bytes "00 0A A9 48 20 D2 FF 60"
    And there is no file "bin/hello"

  Scenario: A name and arguments with spaces and special characters
    Given I write the file "my say.asm":
      """
      * = $0A00
        LDY #0
      next:
        LDA ($AE),Y
        BEQ done
        JSR $FDED
        INY
        BNE next
      done:
        RTS
      """
    And native build is on with the toolchain installed
    When I enter the shell command "'./my say.asm' '*' '$X;' 'a  b'"
    Then the shell shows "* $X;"
    And there is a file "my say.img"

  Scenario: An up-to-date image is not rebuilt and a stale one is
    Given I write the file "hello.asm":
      """
      * = $0A00
        LDA #$41
        JSR $FFD2
        RTS
      """
    And I write the file "hello.img" with the bytes "00 0A A9 42 20 D2 FF 60"
    And the file "hello.asm" is 100 seconds old
    And the file "hello.img" is 10 seconds old
    And native build is on with the toolchain installed
    When I enter the shell command "./hello.asm"
    Then the shell shows "B"
    When the file "hello.img" is 200 seconds old
    And I enter the shell command "./hello.asm"
    Then the shell shows "A"

  Scenario: A C program is built again after an edit of a header
    Given I write the file "src/p.c":
      """
      #include <stdio.h>
      #include "../lib/one.h"
      int main(void) { printf("%d.\n", NUMBER); return 0; }
      """
    And I write the file "lib/one.h":
      """
      #include "two.h"
      """
    And I write text "#define NUMBER 41\n" to "lib/two.h"
    And native build is on with the toolchain installed
    When I enter the shell command "src/p.c"
    Then the shell shows "\n41.\n"
    And the file "src/.p.d" holds text "/lib/mcc/stdio.h\n/lib/mcc/stdio.asm\n/lib/mcc/stdio.def\n../lib/one.h\n../lib/two.h\n.\n"
    When I enter the shell command "src/p.c"
    Then the shell shows "src/p.c\n41.\n/$ "
    When the file "src/.p.i" is 100 seconds old
    And the file "src/.p.asm" is 100 seconds old
    And the file "src/p.img" is 100 seconds old
    And the file "src/p.c" is 200 seconds old
    And the file "lib/one.h" is 200 seconds old
    And I write text "#define NUMBER 42\n" to "lib/two.h"
    And I enter the shell command "src/p.c"
    Then the shell shows "\n42.\n"

  Scenario: A C program is built again after an edit of its assembly
    Given I write the file "src/p.c":
      """
      #include <stdio.h>
      #include "../lib/number.asm"
      int number(void);
      int main(void) { printf("%d.\n", number()); return 0; }
      """
    And I write text "F_number:\nLDA #41\nSTA MCAC\nLDA #0\nSTA MCACH\nRTS\n" to "lib/number.asm"
    And native build is on with the toolchain installed
    When I enter the shell command "src/p.c"
    Then the shell shows "\n41.\n"
    When the file "src/.p.i" is 100 seconds old
    And the file "src/.p.asm" is 100 seconds old
    And the file "src/p.img" is 100 seconds old
    And the file "src/p.c" is 200 seconds old
    And I write text "F_number:\nLDA #42\nSTA MCAC\nLDA #0\nSTA MCACH\nRTS\n" to "lib/number.asm"
    And I enter the shell command "src/p.c"
    Then the shell shows "\n42.\n"

  Scenario: A header with a mistake or missing stops every build until it is right
    Given I write the file "p.c":
      """
      #include "h.h"
      int main(void) { return 0; }
      """
    And native build is on with the toolchain installed
    When I enter the shell command "./p.c"
    Then the shell shows "p.c:1: cannot open h.h"
    When I enter the shell command "./p.c"
    Then the shell shows "p.c:1: cannot open h.h"
    When I write text "#error no\n" to "h.h"
    And I enter the shell command "./p.c"
    Then the shell shows "h.h:1: #error no"
    When I enter the shell command "./p.c"
    Then the shell shows "h.h:1: #error no"
    When I write text "\n" to "h.h"
    And I enter the shell command "./p.c"
    Then there is a file "p.img"

  Scenario: An assembly program is built again after an edit of an include
    Given the root has the system includes
    And I write the file "bin/p.asm":
      """
      .include "../../include/kernal.asm"
      .include "letter.asm"
      * = $0A00
        LDA #LETTER
        JMP KCHROUT
      """
    And I write text "LETTER = 'A'\n" to "bin/letter.asm"
    And native build is on with the toolchain installed
    When I enter the shell command "p"
    Then the shell shows "p\nA"
    And the file "bin/.p.d" holds text "../../include/kernal.asm\nletter.asm\n.\n"
    When I enter the shell command "p"
    Then the shell does not show "run"
    When the file "bin/p.img" is 100 seconds old
    And the file "bin/p.asm" is 200 seconds old
    And I write text "LETTER = 'B'\n" to "bin/letter.asm"
    And I enter the shell command "p"
    Then the shell shows "p\nB"

  Scenario: The names of the lists are only written on request
    Given I write text "* = $0A00\nRTS\n" to "p.asm"
    And I write text "int n;\n" to "q.c"
    And native build is on with the toolchain installed
    When I enter the shell command "asm p.asm"
    And I enter the shell command "cpp q.c"
    Then there is no file ".p.d"
    And there is no file ".q.d"

  Scenario: A C program is preprocessed, compiled, assembled and run
    Given the root has the file "hello.c" from "examples/mcc/hello.c"
    And native build is on with the toolchain installed
    When I enter the shell command "./hello.c"
    Then the shell shows "Hello, World!"
    And there is a file ".hello.i"
    And there is a file ".hello.asm"
    And there is a file "hello.img"
    And there is no file "hello.asm"

  Scenario: A failing stage stops the line
    Given I write the file "bad.c":
      """
      int main(void) { return +; }
      """
    And native build is on with the toolchain installed
    When I enter the shell command "./bad.c"
    Then there is no file "bad.img"
    And the shell prompt is "/$ "

  Scenario: Arguments reach a built program
    Given the root has the file "bin/echo.asm" from "examples/bin/echo.asm"
    And native build is on with the toolchain installed
    When I enter the shell command "echo one two"
    Then the shell shows "one two"

  Scenario: The commands of the shell keep their pipes and redirects
    Given I write text "xyz" to "notes.txt"
    And native build is on with the toolchain installed
    When I enter the shell command "ls | grep notes"
    Then the shell shows "grep notes\nnotes.txt\n/$ "
    And the shell does not show "run "
    When I enter the shell command "cat notes.txt > copy"
    Then the file "copy" holds text "xyz"
    And the shell does not show "run "

  Scenario: The first run keeps its pipe and its redirect
    Given I write the file "bin/both.asm":
      """
      * = $0A00
      next:
        JSR $FD0C
        AND #$7F
        CMP #$04
        BEQ done
        JSR $FDED
        JMP next
      done:
        RTS
      """
    And I write the file "hi.c":
      """
      #include <stdio.h>
      int main(int argc, char *argv[]) { printf("hi %s\n", argv[argc - 1]); return 0; }
      """
    And I write text "xyz\nabc\n" to "notes.txt"
    And native build is on with the toolchain installed
    When I enter the shell command "./hi.c one '$X two' > out && cat out"
    Then the file "out" holds text "hi $X two\n"
    And the shell shows "$X two > out\nhi $X two\n"
    When I write text "old\n" to "log"
    And I enter the shell command "rm hi.img"
    And I enter the shell command "./hi.c three >> log"
    Then the file "log" holds text "old\nhi three\n"
    When I enter the shell command "rm hi.img"
    And I enter the shell command "./hi.c n*s.txt | grep notes | cat > last"
    Then the file "last" holds text "hi notes.txt\n"

  Scenario: What a queued line says next waits for the build
    Given I write the file "a.c":
      """
      #include <stdio.h>
      int main(void) { puts("first"); return 0; }
      """
    And the root has the file "bin/echo.asm" from "examples/bin/echo.asm"
    And the root has the file "bin/make" from "examples/bin/make"
    And I write text "all:\n\t./a.c ; echo second\n\techo third\n" to "Makefile"
    And native build is on with the toolchain installed
    When I enter the shell command "make > log"
    Then the shell shows "\n./a.c\nfirst\n"
    And the shell shows "first\nrun -l /bin/echo.asm\n"
    And the shell shows "33 bytes\nsecond\necho third\nthird\n/$ "

  Scenario: A command that is built sees the status of the command before it
    Given I write the file "no.c":
      """
      int main(void) { return 3; }
      """
    And the root has the file "bin/echo.asm" from "examples/bin/echo.asm"
    And native build is on with the toolchain installed
    When I enter the shell command "./no.c"
    And I enter the shell command "echo $?"
    Then the shell shows "echo $?\n3\n/$ "

  Scenario: A program later in the pipe is built too
    Given I write the file "up.c":
      """
      #include <stdio.h>
      #include <six.h>
      int main(void) {
        int c;
        while ((c = k_rdkey() & 0x7F) != 4) putchar(c >= 'a' && c <= 'z' ? c - 32 : c);
        return 0;
      }
      """
    And I write text "xyz\n" to "notes.txt"
    And native build is on with the toolchain installed
    When I enter the shell command "cat notes.txt | ./up.c > out"
    Then the file "out" holds text "XYZ\n"

  Scenario: A source from the future does not build for ever
    Given I write the file "hello.asm":
      """
      * = $0A00
        RTS
      """
    And the file "hello.asm" is from 5000 seconds ahead
    And native build is on with the toolchain installed
    When I enter the shell command "./hello.asm"
    Then the shell shows "./hello.asm\ncannot build\n/$ "
    And the shell prompt is "/$ "

  Scenario: Without the tools native build falls back to the host
    Given I write the file "hello.asm":
      """
      * = $0A00
        LDA #$48
        JSR $FFD2
        RTS
      """
    And native build is on
    When I enter the shell command "./hello.asm"
    Then the shell shows "H"
    And there is no file "hello.img"

  Scenario: cc stops after the stage it is asked to
    Given I write the file "hi.c":
      """
      int main(void) { return 0; }
      """
    And native build is on with the toolchain installed
    When I enter the shell command "cc -E hi.c"
    Then the file "hi.i" contains "main"
    And there is no file "hi.asm"
    When I enter the shell command "cc -S hi.c"
    Then there is a file "hi.asm"
    And there is no file "a.out"

  Scenario: cc tells how far it is
    Given I write the file "src/hi.c":
      """
      #define N 1
      int main(void) { return N - 1; }
      """
    And native build is on with the toolchain installed
    When I enter the shell command "cc -o hi src/hi.c"
    Then the shell shows "cc -o hi src/hi.c\n1/3 cpp hi.c 2 lines\n2/3 mcc hi.c "
    And the shell shows " lines\n3/3 asm hi.c "
    And the shell shows " bytes\n/$ "
    When I enter the shell command "cc -q -o hi src/hi.c"
    Then the shell prompt is "/$ "
    And the shell shows "cc -q -o hi src/hi.c\n/$ "
    When I enter the shell command "cc -S src/hi.c"
    Then the shell shows "2/2 mcc hi.i "

  Scenario: An error starts on a line of its own
    Given I write the file "bad.c":
      """
      int main(void) {
        int n;
        return m;
      }
      """
    And native build is on with the toolchain installed
    When I enter the shell command "cc bad.c"
    Then the shell shows "\n2/3 mcc bad.c\nbad.c:3: undeclared: m\n/$ "

  Scenario: cc names the image and reports bad usage
    Given I write the file "hello.asm":
      """
      * = $0A00
        RTS
      """
    And native build is on with the toolchain installed
    When I enter the shell command "cc -o out.img hello.asm"
    Then the file "out.img" holds the bytes "00 0A 60"
    When I enter the shell command "cc hello.asm"
    Then the file "a.out" holds the bytes "00 0A 60"
    When I enter the shell command "cc -E hello.asm"
    Then the shell shows "usage: cc [-E] [-S] [-u] [-q] [-overlay|-paged] [-65c02] [-o out] file.c|file.asm"

  Scenario: A full build leaves a hand-written .asm beside the source alone
    Given I write the file "hi.asm":
      """
      * = $0A00
        RTS
      """
    And I write the file "hi.c":
      """
      int main(void) { return 0; }
      """
    And native build is on with the toolchain installed
    When I enter the shell command "cc -o hi.img hi.c"
    Then the file "hi.asm" contains "RTS"
    And there is a file ".hi.asm"

  Scenario: A tool image too large to load does not turn native build on
    Given I write the file "bin/hello.asm":
      """
      * = $0A00
        LDA #$48
        JSR $FFD2
        RTS
      """
    And native build is on with the toolchain installed
    And I write the file "bin/run" with the bytes "00 D0 EA"
    When I enter the shell command "hello"
    Then the shell shows "H"
    And there is no file "bin/hello.img"

  Scenario: cc builds the carols player from its C source
    Given the root has the file "carols.c" from "examples/bin/carols.c"
    And the root has the file "carols.h" from "examples/bin/carols.h"
    And native build is on with the toolchain installed
    When I enter the shell command "cc -o carols.img carols.c"
    Then there is a file "carols.img"
    And the shell does not show ".c:"
    And the shell does not show ".h:"

  Scenario: cc, run and make built by mcc do their work
    Given the root has the file "bin/cc.c" from "examples/bin/cc.c"
    And the root has the file "bin/run.c" from "examples/bin/run.c"
    And the root has the file "bin/make.c" from "examples/bin/make.c"
    And the root has the file "src/cc/stages.c" from "examples/src/cc/stages.c"
    And the root has the file "hello.c" from "examples/mcc/hello.c"
    And I write text "again: hello.img\n\t./hello.img\n" to "Makefile"
    And native build is on with the toolchain installed
    When I enter the shell command "cc -o /bin/cc2 bin/cc.c"
    And I enter the shell command "cc -o /bin/run2 bin/run.c"
    And I enter the shell command "cc -o /bin/make2 bin/make.c"
    And I enter the shell command "cc2 -o hello.img hello.c"
    Then there is a file "hello.img"
    When I enter the shell command "make2"
    Then the shell shows "Hello, World!"
    When I enter the shell command "run2 /hello.c"
    Then the shell shows "Hello, World!"

  Scenario: cc -overlay splits a program over the aux banks
    Given the root has the file "many.c" from "examples/mcc/many.c"
    And native build is on with the toolchain installed
    When I enter the shell command "cc -overlay -o /bin/many many.c"
    And I enter the shell command "many"
    Then the shell shows "sum 11175"
    And the file ".many.asm" contains ".overlay 0"

  Scenario: cc -paged builds a program whose segments stay in its image
    Given the root has the file "many.c" from "examples/mcc/many.c"
    And native build is on with the toolchain installed
    When I enter the shell command "cc -paged -o /bin/many many.c"
    And I enter the shell command "many"
    Then the shell shows "sum 11175"
    And the file ".many.asm" contains ".overlay 6"

  Scenario: The song file is built in the machine
    Given the root has the file "lib/carols/songs.asm" from "examples/lib/carols/songs.asm"
    And the root has the file "want" from "examples/lib/carols/songs"
    And native build is on with the toolchain installed
    When I enter the shell command "asm lib/carols/songs.asm"
    Then the file "lib/carols/songs" is the same as "want"

  Scenario: cc takes one of the overlay options
    Given the root has the file "many.c" from "examples/mcc/many.c"
    And native build is on with the toolchain installed
    When I enter the shell command "cc -paged -overlay many.c"
    Then the shell shows "usage: cc [-E] [-S] [-u] [-q] [-overlay|-paged] [-65c02] [-o out] file.c|file.asm"
    And there is no file "a.out"

  Scenario: A program that is built keeps its redirects and pipes
    Given I write the file "bin/hi.asm":
      """
      * = $0A00
        LDA #$48
        JSR $FDED
        LDA #$0D
        JMP $FDED
      """
    And native build is on with the toolchain installed
    When I enter the shell command "hi"
    Then there is a file "bin/hi.img"
    When I enter the shell command "hi > out.txt"
    Then the file "out.txt" holds text "H\n"
    When I enter the shell command "hi | grep -n H"
    Then the shell shows "1:H"

  Scenario: cc writes assembly for the 65C02
    Given the root has the file "hello.c" from "examples/hello.c"
    And native build is on with the toolchain installed
    When I enter the shell command "cpp hello.c > hello.i"
    And I enter the shell command "mcc -65c02 hello.i"
    And I enter the shell command "mv hello.asm want.asm"
    And I enter the shell command "cc -S -65c02 hello.c"
    Then the file "hello.asm" contains "STZ MCAC"
    And the file "hello.asm" is the same as "want.asm"

  Scenario: Nothing in the machine builds a program for the 65C02
    Given the root has the file "hello.c" from "examples/hello.c"
    And native build is on with the toolchain installed
    When I enter the shell command "cc -65c02 -o hello hello.c"
    Then the shell shows "usage: cc [-E] [-S] [-u] [-q] [-overlay|-paged] [-65c02] [-o out] file.c|file.asm"
    And there is no file "hello"
    And there is no file ".hello.asm"
