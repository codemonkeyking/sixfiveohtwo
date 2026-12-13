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
