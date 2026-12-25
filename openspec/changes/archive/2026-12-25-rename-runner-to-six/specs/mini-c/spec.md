# Spec Delta

## RENAMED Requirements

- FROM: `### Requirement: go65.h binds the kernal and hardware for mcc`
- TO: `### Requirement: six.h binds the kernal and hardware for mcc`

## MODIFIED Requirements

### Requirement: The memory manager from C
`<six.h>` MUST declare `mm_stash(main, bank, off, len)` and `mm_fetch(main, bank, off, len)`, which copy `len` bytes between main memory and aux bank 1–3 and return 0, or non-zero for a bad bank.

#### Scenario: Round trip through a bank
- **WHEN** a program stashes `"bank"` into bank 2 at offset 0, fetches it into a zeroed buffer, and prints it
- **THEN** the screen shows `bank`

### Requirement: six.h binds the kernal and hardware for mcc
`<six.h>` MUST declare every `k_` and `mm_` function of the cc65 header `include/six.h`, with the same name, argument order and return value. A function present in one header and missing from the other MUST fail the tests.

#### Scenario: Draw from C
- **GIVEN** a program that includes `<six.h>` and calls `k_hplot(300, 10, 5)` on hires page 1
- **WHEN** it is built with `cpp`, `mcc` and `asm` and run
- **THEN** the byte at column 300, row 10 of page 1 is 5

#### Scenario: A call with nine arguments
- **WHEN** a program copies a rectangle with `mm_rectkey`
- **THEN** the bytes equal to the key are left out and the others are copied

### Requirement: The compiler tools use a small header
`<sixsys.h>` MUST declare `mm_stash`, `mm_fetch`, `six_stat` and `six_queue` only, for cc65 and for mcc. A program MUST include `<six.h>` or `<sixsys.h>`, not both.

#### Scenario: mcc still compiles itself
- **WHEN** `mcc` compiles its own source with `-overlay` and the result compiles `hello.c`
- **THEN** the output is the same as that of the cc65 build
