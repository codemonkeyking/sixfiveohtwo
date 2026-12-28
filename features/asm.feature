Feature: The 6502 assembler (ADR 0096)

  asm assembles a .asm file into a load image, so a program can go from source
  to a runnable binary inside the machine.

  Background:
    Given a reset processor
    And a file workspace
    And the root has the assembler

  Scenario: Assemble hello
    Given I write the file "hello.asm":
      """
      * = $0A00
      LDA #$42
      RTS
      """
    When I enter the shell command "asm hello.asm"
    Then the shell prompt is "/$ "
    And the file "hello" holds the bytes "00 0A A9 42 60"
    And there is no file "hello.tmp"

  Scenario: The image of a mini-C program matches the host assembler and runs
    Given the root has the mini-C compiler
    And the root has the file "hello.c" from "examples/mcc/hello.c"
    When I enter the shell command "mcc hello.c"
    And I enter the shell command "asm hello.asm"
    Then the image "hello" matches the host assembler on "hello.asm"
    When I enter the shell command "./hello"
    Then the shell shows "Hello, World!"

  Scenario: Overlay sections become segments of the image
    Given I write the file "parts.asm":
      """
      * = $0A00
        JSR one
        .overlay 1
      one:
        LDA #<two
        JMP two
        .overlay 0
      two:
        RTS
        .overlay
      data:
        .byte $11, $22
        .overlay 1
      three:
        LDA data
        RTS
        * = $0A08
        .byte $33
      """
    When I enter the shell command "asm parts.asm"
    Then the file "parts" holds the bytes "FF FF 00 0A 09 00 00 0A 20 00 78 11 22 00 00 00 33 02 00 01 00 60 01 09 00 A9 00 4C 00 78 AD 03 0A 60"
    And the image "parts" matches the host assembler on "parts.asm"
    And the directory "." holds no file that starts with "parts.t"

  Scenario: Segments that stay in the file
    Given I write text "* = $0A00\n  RTS\n.overlay 31\n  LDA #$31\n.overlay 6\nsix:\n  JMP six\n.overlay 31\n  LDX #$32\n" to "far.asm"
    When I enter the shell command "asm far.asm"
    Then the image "far" matches the host assembler on "far.asm"
    And the directory "." holds no file that starts with "far.t"

  Scenario: A failed assembly leaves no segment files
    Given I write text "* = $0A00\n.overlay 6\n  NOP\n.overlay 31\n  BNE far\n.org $0B00\nfar: NOP\n" to "bad.asm"
    When I enter the shell command "asm bad.asm"
    Then the shell shows "bad.asm:5: "
    And the directory "." holds no file that starts with "bad.t"

  Scenario: A program split over overlays runs from its image
    Given the root has the mini-C compiler
    And the root has the file "many.c" from "examples/mcc/many.c"
    When I enter the shell command "mcc -overlay -segsize 2000 many.c"
    And I enter the shell command "asm many.asm"
    Then the image "many" matches the host assembler on "many.asm"
    When I enter the shell command "./many"
    Then the shell shows "sum 11175"

  Scenario: Main bytes that reach the overlay window are an error
    Given I write text "* = $7700\n.overlay 0\nNOP\n.overlay\n* = $7801\nNOP\n" to "far.asm"
    When I enter the shell command "asm far.asm"
    Then the shell shows "the program passes the overlay window at $7800"
    And there is no file "far"

  Scenario: Short names that are not instructions
    Given I write the file "short.asm":
      """
      * = $0B00
      HFG = $1B
      hbg = $1C
      N = 5
      top:
        LDA #N
        STA HFG
        LDX hbg
        JMP top
      """
    When I enter the shell command "asm short.asm"
    Then the file "short" holds the bytes "00 0B A9 05 85 1B A6 1C 4C 00 0B"
    And the image "short" matches the host assembler on "short.asm"

  Scenario: Lines that nothing uses are left out
    Given I write the file "need.asm":
      """
      * = $0B00
      seven = 7
        JSR first
        LDA #<table
        BEQ branched
      branched:
        RTS
      .need first second
      first:
        JSR second
      second:
        JMP last+1
      .need seven defined first
        .byte $EE
      .need branched unused
      unused:
        .byte $EE
      .need table
      table:
        .byte $AA, >word
      .need last
      last:
        NOP
        RTS
      .need word
      word:
        .byte $BB
      .endneed
        .byte $CC
      """
    When I enter the shell command "asm need.asm"
    Then the shell prompt is "/$ "
    And the image "need" matches the host assembler on "need.asm"
    And the file "need" holds the bytes "00 0B 20 08 0B A9 0E F0 00 60 20 0B 0B 4C 11 0B AA 0B EA 60 BB CC"

  Scenario: Every addressing mode, forward labels and low and high bytes
    Given I write the file "modes.asm":
      """
      * = $0B00
      ZPAD = $20
      start:
        LDA #<table
        LDX #>table
        LDA ZPAD
        LDA ZPAD,X
        LDX ZPAD,Y
        STA $1234
        STA $1234,X
        STA $1234,Y
        LDA (ZPAD,X)
        LDA (ZPAD),Y
        JMP (vector)
        JSR later
        ASL A
        ROL ZPAD
        BNE done
        INX
      done:
        BEQ start
        RTS
      later:
        RTS
      vector:
        UNUSED = 1
      table:
        .byte $01, 2, <later, >later, <later+1
        .text "Hi;there"
      """
    When I enter the shell command "asm modes.asm"
    Then the shell prompt is "/$ "
    And the image "modes" matches the host assembler on "modes.asm"

  Scenario: Branches with a J are as long as they must be
    Given I write the file "far.asm":
      """
      .macro gap
        .text "0123456789012345678901234567890123456789012345678901234567890123"
      .endmacro
      * = $0B00
      near:
        JEQ near
        JNE far
        gap
        gap
      far:
        RTS
        JMP far
      """
    When I enter the shell command "asm far.asm"
    Then the shell prompt is "/$ "
    And the image "far" matches the host assembler on "far.asm"

  Scenario: Character literals give the same image as the host assembler
    Given I write the file "chars.asm":
      """
      * = $0B00
        LDA #'H'
        CMP #';' ; a comment
        LDX #'"'
        LDY #' '
        .byte 'a', ',', ''', 'z'
        .text "it's;"
      """
    When I enter the shell command "asm chars.asm"
    Then the shell prompt is "/$ "
    And the image "chars" matches the host assembler on "chars.asm"

  Scenario: Macros and includes, relative and from the root
    Given I write the file "lib/defs.asm":
      """
      .macro load2 first, second
        LDA #first
        LDX #second
      .endmacro
      SCREEN = $0400
      """
    And I write the file "lib/more.asm":
      """
      .include "defs.asm"
      """
    And I write the file "prog.asm":
      """
      * = $0A00
      .include "/lib/more.asm"
        load2 1, 2
        STA SCREEN
        RTS
      """
    When I enter the shell command "asm prog.asm"
    Then the shell prompt is "/$ "
    And the file "prog" holds the bytes "00 0A A9 01 A2 02 8D 00 04 60"
    And the image "prog" matches the host assembler on "prog.asm"

  Scenario: Zero fill, a later origin and a name with no origin
    Given I write the file "gap.asm":
      """
      * = $0B00
      RTS
      * = $0B04
      .byte 7
      """
    And I write the file "plain.asm":
      """
      RTS
      """
    When I enter the shell command "asm gap.asm"
    And I enter the shell command "asm plain.asm"
    Then the file "gap" holds the bytes "00 0B 60 00 00 00 07"
    And the file "plain" holds the bytes "00 0A 60"

  Scenario: Wrong extension and no argument
    When I enter the shell command "asm hello.c"
    Then the shell shows "usage: asm [-d] [-p place] [-o out] file.asm"
    When I enter the shell command "asm"
    Then the shell shows "usage: asm [-d] [-p place] [-o out] file.asm"
    And there is no file "hello"

  Scenario: An undefined label is reported and leaves the old image alone
    Given I write the file "bad.asm":
      """
      * = $0A00
      NOP
      JMP nowhere
      """
    And I write the file "bad" with the bytes "00 0A EA"
    When I enter the shell command "asm bad.asm"
    Then the shell shows "bad.asm:3: undefined label: nowhere"
    And the file "bad" holds the bytes "00 0A EA"
    And there is no file "bad.tmp"

  Scenario Outline: Errors name the line
    Given I write text "<source>" to "bad.asm"
    When I enter the shell command "asm bad.asm"
    Then the shell shows "bad.asm:<line>: <message>"
    And there is no file "bad"
    And there is no file "bad.tmp"

    Examples:
      | source                              | line | message                             |
      | NOP\nZZZ\n                          | 2    | unknown mnemonic: ZZZ               |
      | BNE far\n.org $0B00\nfar: NOP\n     | 1    | branch out of range: far            |
      | LDA #$1FF\n                         | 1    | value does not fit a byte: $1FF     |
      | NOP\n.overlay 32\n                  | 2    | an overlay is 0 to 31: .overlay 32  |
      | GO\n                                | 1    | unsupported: GO                     |
      | NOP\nLda = 5\n                      | 2    | a name cannot be an instruction: Lda |
      | X = later\nlater:\n                 | 1    | invalid constant: X = later         |
      | NOP\nLDA 70000\n                    | 2    | value does not fit 16 bits: 70000   |
      | STX $1234,X\n                       | 1    | unknown mnemonic: STX               |
      | .need\n                             | 1    | invalid .need: .need                |
      | .macro m a\nNOP\n.endmacro\nm\n     | 4    | macro m needs 1 arguments, got 0    |
      | * = $FFFF\nNOP\nNOP\n               | 3    | the program passes $FFFF            |
      | .macro m\nNOP\n                     | 2    | missing .endmacro                   |
      | RTS\n.org $0A00\nNOP\n              | 3    | origin moves backwards              |
      | LDA #'HI'\n                        | 1    | undefined label: 'HI'               |
      | LDA #''\n                          | 1    | undefined label: ''                 |

  Scenario: A missing include and an include cycle are reported
    Given I write the file "gone.asm":
      """
      NOP
      .include "nothere.asm"
      """
    And I write the file "loop.asm":
      """
      NOP
      .include "loop.asm"
      """
    When I enter the shell command "asm gone.asm"
    Then the shell shows "gone.asm:2: cannot include: nothere.asm"
    When I enter the shell command "asm loop.asm"
    Then the shell shows "loop.asm:2: include cycle: loop.asm"

  Scenario Outline: The image of each example matches the host assembler
    Given the root has the system includes
    And the root has the file "<path>" from "<path>"
    When I enter the shell command "asm <path>"
    Then the shell prompt is "/$ "
    And the image "<image>" matches the host assembler on "<path>"

    Examples:
      | path | image |
      | examples/bin/date.asm | examples/bin/date |
      | examples/bin/echo.asm | examples/bin/echo |
      | examples/bin/vi.asm | examples/bin/vi |
      | examples/dots.asm | examples/dots |
      | examples/hello-world.asm | examples/hello-world |
      | examples/life.asm | examples/life |
      | examples/lorem.asm | examples/lorem |
      | examples/mandel.asm | examples/mandel |
      | examples/orbits.asm | examples/orbits |
      | examples/paint.asm | examples/paint |
      | examples/rscroll.asm | examples/rscroll |
      | examples/scroll.asm | examples/scroll |
      | examples/shapes.asm | examples/shapes |
      | examples/spin.asm | examples/spin |
      | examples/sprites.asm | examples/sprites |
      | examples/ttt.asm | examples/ttt |
      | examples/wheel.asm | examples/wheel |

  Scenario Outline: The image of each mini-C sample matches the host assembler
    Given the root has the mini-C compiler
    And the root has the file "<name>.c" from "examples/mcc/<name>.c"
    When I enter the shell command "mcc <name>.c"
    And I enter the shell command "asm <name>.asm"
    Then the shell prompt is "/$ "
    And the image "<name>" matches the host assembler on "<name>.asm"

    Examples:
      | name    |
      | args    |
      | branch  |
      | calc    |
      | data    |
      | goto    |
      | library |
      | loops   |
      | many    |
      | ops     |
      | pointers |
      | structs |
      | switch  |
      | types   |

  Scenario: The system includes are found when the root is examples
    Given the root has the file "life.asm" from "examples/life.asm"
    And the root has the file "bin/date.asm" from "examples/bin/date.asm"
    When I enter the shell command "asm life.asm"
    And I enter the shell command "asm bin/date.asm"
    Then the shell prompt is "/$ "
    And there is a file "life"
    And there is a file "bin/date"

  Scenario: -o writes the image elsewhere
    Given I write the file "hello.asm":
      """
      * = $0A00
      RTS
      """
    When I enter the shell command "asm -o out.img hello.asm"
    Then the file "out.img" holds the bytes "00 0A 60"
    And there is no file "hello"
    When I enter the shell command "asm -o"
    Then the shell shows "usage: asm [-d] [-p place] [-o out] file.asm"
