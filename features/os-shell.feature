Feature: OS shell on a mounted root

  Background:
    Given a reset processor
    And a file workspace

  Scenario: Boot shows the root prompt
    Given a mounted root
    Then the shell prompt is "/$ "

  Scenario: cd changes the prompt and reports a missing directory
    Given I write text "x" to "a.txt"
    And a mounted root
    When I enter the shell command "mkdir bin"
    And I enter the shell command "cd bin"
    Then the shell prompt is "/bin$ "
    When I enter the shell command "cd nope"
    Then the shell shows "cd: nope: No such file or directory"
    And the shell prompt is "/bin$ "

  Scenario: mkdir makes a directory that ls lists
    Given a mounted root
    When I enter the shell command "mkdir src"
    And I enter the shell command "ls"
    Then the shell shows "src/"
    And the directory "src" exists

  Scenario: ls -l shows type and size
    Given I write text "12345" to "a.txt"
    And a mounted root
    When I enter the shell command "mkdir bin"
    And I enter the shell command "ls -l"
    Then the shell shows "-        5 a.txt\nd        - bin/"

  Scenario: ls shows names that start with a dot only with -a
    Given a mounted root
    When I enter the shell command "mkdir d"
    And I write text "x" to "d/.x"
    And I write text "x" to "d/a"
    And I write text "x" to "d/b"
    And I enter the shell command "ls d"
    Then the shell shows "ls d\na  b\n/$ "
    When I enter the shell command "ls -a d"
    Then the shell shows "ls -a d\n.x  a   b\n/$ "

  Scenario: ls prints names in columns, in order down each
    Given a mounted root
    When I enter the shell command "mkdir d"
    And I write text "x" to "d/a-long-name-of-26-letters1"
    And I write text "x" to "d/a-long-name-of-26-letters2"
    And I write text "x" to "d/a-long-name-of-26-letters3"
    And I enter the shell command "ls d"
    Then the shell shows "ls d\na-long-name-of-26-letters1  a-long-name-of-26-letters3\na-long-name-of-26-letters2\n/$ "

  Scenario: ls prints a name a line when one is too long for two columns
    Given a mounted root
    When I enter the shell command "mkdir d"
    And I write text "x" to "d/a"
    And I write text "x" to "d/b23456789012345678901234567890123456789"
    And I write text "x" to "d/c"
    And I enter the shell command "ls d"
    Then the shell shows "ls d\na\nb23456789012345678901234567890123456789\nc\n/$ "

  Scenario: ls into a file or a pipe prints a name a line
    Given a mounted root
    When I enter the shell command "mkdir d"
    And I write text "x" to "d/a"
    And I write text "x" to "d/b"
    And I enter the shell command "ls d > list.txt"
    Then the file "list.txt" holds text "a\nb\n"
    When I enter the shell command "ls d | cat"
    Then the shell shows "ls d | cat\na\nb\n/$ "

  Scenario: A wildcard becomes the names that match
    Given I write text "1\n" to "a.txt"
    And I write text "2\n" to "b.txt"
    And I write text "3\n" to "c.asm"
    And a mounted root
    When I enter the shell command "ls *.txt"
    Then the shell shows "ls *.txt\na.txt  b.txt\n/$ "
    When I enter the shell command "cat ?.txt > all.txt"
    Then the file "all.txt" holds text "1\n2\n"
    When I enter the shell command "rm *.o"
    Then the shell shows "rm: *.o: No such file or directory"

  Scenario: A wildcard names files in another directory
    Given a mounted root
    When I enter the shell command "mkdir src"
    And I write text "x" to "src/a.c"
    And I write text "x" to "src/b.c"
    And I write text "x" to "src/b.h"
    And I enter the shell command "rm src/*.c"
    And I enter the shell command "ls src"
    Then the shell shows "ls src\nb.h\n/$ "

  Scenario: Names that do not fit the line run nothing
    Given a mounted root
    When I enter the shell command "mkdir d"
    And I write text "x" to "d/a-name-of-a-good-fifty-characters-for-this-test-1"
    And I write text "x" to "d/a-name-of-a-good-fifty-characters-for-this-test-2"
    And I enter the shell command "rm d/* d/* d/*"
    Then the shell shows "rm d/* d/* d/*\ntoo many arguments\n/$ "
    When I enter the shell command "ls d | cat"
    Then the shell shows "test-1\na-name-of-a-good-fifty-characters-for-this-test-2\n/$ "

  Scenario: cat does not read its own output
    Given I write text "1\n" to "a"
    And I write text "old\n" to "all"
    And a mounted root
    When I enter the shell command "cat a all > all"
    Then the file "all" holds text "1\ncat: all: File is the output\n"

  Scenario: cat prints files in order
    Given I write text "1\n" to "a"
    And I write text "2\n" to "b"
    And a mounted root
    When I enter the shell command "cat a b"
    Then the shell shows "1\n2\n"

  Scenario: cat > writes typed lines until Ctrl+D
    Given a mounted root
    When I enter the shell command "cat > n.txt"
    And I press "hello\r^D"
    Then the file "n.txt" holds text "hello\n"
    And the shell prompt is "/$ "

  Scenario: Tab in the line editor types spaces up to the next multiple of 4
    Given a mounted root
    When I enter the shell command "cat > n.txt"
    And I press "\thi\ra\tb\r^D"
    Then the file "n.txt" holds text "    hi\na   b\n"
    And the shell prompt is "/$ "

  Scenario: Tab at the prompt completes a name
    Given I write text "xyz\n" to "notes.txt"
    And a mounted root
    When I press "cat no\t\r"
    Then the shell shows "cat notes.txt \nxyz\n"

  Scenario: Double redirects append
    Given I write text "1\n" to "a"
    And a mounted root
    When I enter the shell command "cat a >> b"
    And I enter the shell command "cat a >> b"
    Then the file "b" holds text "1\n1\n"

  Scenario: A variable stands for its value
    Given I write text "xyz\n" to "notes.txt"
    And a mounted root
    When I enter the shell command "F=notes"
    And I enter the shell command "cat $F.txt"
    Then the shell shows "xyz\n"

  Scenario: sh runs the lines of a file
    Given I write text "# two lines\ncat a > b\ncat b\n" to "go"
    And I write text "1\n" to "a"
    And a mounted root
    When I enter the shell command "sh go"
    Then the shell shows "1\n"

  Scenario: The exit status of the last command
    Given the root has the sample program "echo"
    And I write text "xyz\n" to "a.txt"
    And a mounted root
    When I enter the shell command "grep zzz a.txt"
    And I enter the shell command "echo $?"
    Then the shell shows "1\n"
    When I enter the shell command "nosuch"
    And I enter the shell command "echo $?"
    Then the shell shows "127\n"

  Scenario: A script takes arguments
    Given the root has the sample program "echo"
    And I write text "echo $0 $# $2 $1\n" to "go"
    And a mounted root
    When I enter the shell command "sh go a b"
    Then the shell shows "go 2 b a\n"

  Scenario: The last word of the previous command
    Given I write text "xyz\n" to "notes.txt"
    And a mounted root
    When I enter the shell command "ls notes.txt"
    And I enter the shell command "cat $_"
    Then the shell shows "xyz\n"

  Scenario: An earlier line is mended and entered again
    Given I write text "xyz\n" to "ab"
    And a mounted root
    When I enter the shell command "cat a"
    And I press "\e[Ab\r"
    Then the shell shows "cat ab\nxyz\n"

  Scenario: cat copies one file to another
    Given I write text "xyz" to "a"
    And a mounted root
    When I enter the shell command "cat a > b"
    Then the file "b" holds text "xyz"

  Scenario: A /bin program gets its arguments
    Given the root has the sample program "echo"
    And a mounted root
    When I enter the shell command "echo one two"
    Then the shell shows "one two\n/$ "

  Scenario: An unknown command is reported
    Given a mounted root
    When I enter the shell command "frob"
    Then the shell shows "frob: command not found"

  Scenario: A program aimed at ROM is refused
    Given I write text "* = $F000\nRTS\n" to "bad.asm"
    And a mounted root
    When I enter the shell command "mkdir bin"
    And I enter the shell command "cat bad.asm > bin/bad.asm"
    And I enter the shell command "bad"
    Then the shell shows "bad: writes firmware at $F000"

  Scenario: mon enters the monitor
    Given a mounted root
    When I enter the shell command "mon"
    Then the monitor is at the * prompt

  Scenario: A file runs by its relative path
    Given I write text "* = $A000\n  LDA #$48\n  JSR $FDED\n  LDA #$0D\n  JMP $FDED\n" to "h.asm"
    And a mounted root
    When I enter the shell command "./h.asm"
    Then the shell shows "H\n/$ "

  Scenario: A missing path is reported
    Given a mounted root
    When I enter the shell command "x/hi"
    Then the shell shows "x/hi: No such file or directory"

  Scenario: rm removes files and reports a directory
    Given I write text "x" to "a.txt"
    And a mounted root
    When I enter the shell command "mkdir bin"
    And I enter the shell command "rm a.txt"
    Then there is no file "a.txt"
    When I enter the shell command "rm bin"
    Then the shell shows "rm: bin: Is a directory"
    And the directory "bin" exists

  Scenario: Rename a file
    Given I write text "x" to "a.txt"
    And a mounted root
    When I enter the shell command "mv a.txt b.txt"
    Then there is no file "a.txt"
    And the file "b.txt" holds text "x"

  Scenario: Move a file into a directory
    Given I write text "x" to "a.txt"
    And a mounted root
    When I enter the shell command "mkdir docs"
    And I enter the shell command "mv a.txt docs"
    Then there is no file "a.txt"
    And the file "docs/a.txt" holds text "x"
    When I enter the shell command "mv nope b.txt"
    Then the shell shows "mv: nope: No such file or directory"

  Scenario: more pauses after 23 rows
    Given I write text "1\n2\n3\n4\n5\n6\n7\n8\n9\n10\n11\n12\n13\n14\n15\n16\n17\n18\n19\n20\n21\n22\n23\n24\n25\n" to "long.txt"
    And a mounted root
    When I enter the shell command "more long.txt"
    Then the shell shows "22\n23\n--More--"
    When I press " "
    Then the shell shows "24\n25\n/$ "

  Scenario: more quits on q
    Given I write text "1\n2\n3\n4\n5\n6\n7\n8\n9\n10\n11\n12\n13\n14\n15\n16\n17\n18\n19\n20\n21\n22\n23\n24\n25\n" to "long.txt"
    And a mounted root
    When I enter the shell command "more long.txt"
    And I press "q"
    Then the shell prompt is "--More--        /$ "

  Scenario: Output of any command goes to a file
    Given a mounted root
    When I enter the shell command "mkdir bin"
    And I enter the shell command "ls > list.txt"
    Then the file "list.txt" holds text "bin/\nlist.txt\n"
    And the shell shows "ls > list.txt\n/$ "

  Scenario: Input and output redirect together
    Given I write text "xyz" to "a"
    And a mounted root
    When I enter the shell command "cat < a > b"
    Then the file "b" holds text "xyz"

  Scenario: clear blanks the screen
    Given I write text "x" to "alpha"
    And a mounted root
    When I enter the shell command "ls"
    And I enter the shell command "clear"
    Then screen row 0 is "/$"
    And screen row 1 is ""

  Scenario: clear restores every text palette slot a program changed
    Given a mounted root
    When I poke $00 into text bank $131C
    And I poke $00 into text bank $1304
    And I enter the shell command "clear"
    Then text bank $131C is $AA
    And text bank $1304 is $98
    And text bank $133C is $FF

  Scenario: Redirected clear writes nothing
    Given I write text "x" to "alpha"
    And a mounted root
    When I enter the shell command "ls"
    And I enter the shell command "clear > out.txt"
    Then the file "out.txt" holds text ""
    And screen row 1 is "alpha  bin/"

  Scenario: A bad redirect stops the command
    Given a mounted root
    When I enter the shell command "cat < nope.txt"
    Then the shell shows "nope.txt: No such file or directory"
    When I enter the shell command "cat >"
    Then the shell shows "missing file after >"

  Scenario: Commands chain through pipes
    Given I write text "xyz" to "a"
    And a mounted root
    When I enter the shell command "cat a | cat | cat > b"
    Then the file "b" holds text "xyz"
    When I enter the shell command "ls"
    Then the shell shows "a     b     bin/\n/$ "

  Scenario: Piped output pages through more
    Given I write text "1\n2\n3\n4\n5\n6\n7\n8\n9\n10\n11\n12\n13\n14\n15\n16\n17\n18\n19\n20\n21\n22\n23\n24\n25\n" to "long.txt"
    And a mounted root
    When I enter the shell command "cat long.txt | more"
    Then the shell shows "23\n--More--"

  Scenario: A bad pipeline stops the line
    Given a mounted root
    When I enter the shell command "ls |"
    Then the shell shows "missing command near |"
    When I enter the shell command "nope | more"
    Then the shell shows "nope: command not found"
    And the shell shows "nope: command not found\n/$ "

  Scenario: A program cannot break the stage list
    Given the root has the sample program "echo"
    And I write text "* = $0A00\n  LDX #0\n  LDA #$FF\nsmash:\n  STA $0200,X\n  STA $0300,X\n  INX\n  BNE smash\n  LDX #10\nzero:\n  STA $50,X\n  DEX\n  BPL zero\n  RTS\n" to "bin/thrash.asm"
    And a mounted root
    When I enter the shell command "thrash | echo ok | echo done > out.txt"
    Then the file "out.txt" holds text "done\n"

  Scenario: Redirect and pipe errors name the operator
    Given a mounted root
    When I enter the shell command "ls > a > b"
    Then the shell shows "too many redirects"
    When I enter the shell command "ls | ls < a"
    Then the shell shows "misplaced redirect"
    When I enter the shell command "ls > a | ls"
    Then the shell shows "misplaced redirect"
    When I enter the shell command "ls <"
    Then the shell shows "missing file after <"
    When I enter the shell command "| ls"
    Then the shell shows "missing command near |"
    When I enter the shell command "> a"
    Then the shell shows "missing command"

  Scenario: Redirect words need spaces around them
    Given I write text "xyz" to "a"
    And a mounted root
    When I enter the shell command "cat a>b"
    Then the shell shows "a>b: No such file or directory"

  Scenario: The loader refuses a file that is not an image
    Given I write text "x" to "tiny"
    And a mounted root
    When I enter the shell command "./tiny"
    Then the shell shows "not an executable"

  Scenario: A cycle limit outlives piped input
    Given I write the file "wait.asm":
      """
      * = $A000
      loop:
        BRK
        LDA $27
        BPL loop
        LDA #$4B
        JMP $FDED
      """
    When a shell session limited to 1000000 cycles reads "./wait.asm\r"
    Then at least 1000000 cycles pass
    And the shell does not show "interrupted"
    And the shell does not show "K"

  Scenario: Quotes keep a name together
    Given I write text "xyz" to "a b"
    And a mounted root
    When I enter the shell command "cat 'a b'"
    Then the shell shows "xyz"
    When I enter the shell command "cp 'a b' 'c d'"
    Then the file "c d" holds text "xyz"
    When I enter the shell command "cat it's"
    Then the shell shows "missing '"

  Scenario: A command after a success and after a failure
    Given I write text "xyz" to "a"
    And a mounted root
    When I enter the shell command "cat a && mkdir yes || mkdir no"
    Then the shell shows "xyz"
    When I enter the shell command "cat nope && mkdir bad || cp a or ; mkdir always"
    And I enter the shell command "ls"
    Then the shell shows "always/  bin/     or       yes/"

  Scenario: A script chooses by the exit status and repeats lines for each file
    Given I write text "milk\n" to "a.txt"
    And I write text "bread\n" to "b.txt"
    And I write text "for f in *.txt ; do\n  if grep $1 $f > found ; then\n    cat found\n  else\n    ls $f\n  fi\ndone\n" to "go"
    And a mounted root
    When I enter the shell command "sh go milk"
    Then the shell shows "sh go milk\nmilk\nb.txt\n/$ "

  Scenario: A block without its end is reported
    Given a mounted root
    When I enter the shell command "if ls ; then ls"
    Then the shell shows "bin/\nbin/\nmissing fi\n/$ "
