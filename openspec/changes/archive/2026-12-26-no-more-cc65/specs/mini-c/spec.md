# Spec Delta

## ADDED Requirements

### Requirement: Far calls spare the hardware stack
A call from one overlay segment to another MUST take no more bytes of the 6502's stack than a plain call. The caller's address and segment MUST wait in page `$0300`, which has room for 85 such calls inside one another.

#### Scenario: Deep recursion across segments
- **WHEN** `mcc`, which is split into segments, compiles its own source
- **THEN** it ends, and writes the assembly of the image that ran

## MODIFIED Requirements

### Requirement: Generated programs keep to the C memory map
A generated program MUST load at `$0A00`. Its runtime MUST use only zero page `$C0`–`$FF` and a stack below `$D000` (ADR 0071), and MUST NOT write the OS slots `$A0`–`$AF` except through syscalls and for the exit status.

#### Scenario: Shell state survives a program
- **GIVEN** a compiled hello
- **WHEN** it runs twice in a row
- **THEN** both runs print `hello, world` and the prompt shows the same directory

### Requirement: six.h binds the kernal and hardware for mcc
`<six.h>` MUST declare every `k_` and `mm_` function that `docs/six-h.md` describes, as it is written there, and its registers MUST have the addresses of `include/kernal.asm`. A difference MUST fail the tests.

#### Scenario: Draw from C
- **GIVEN** a program that includes `<six.h>` and calls `k_hplot(300, 10, 5)` on hires page 1
- **WHEN** it is built with `cpp`, `mcc` and `asm` and run
- **THEN** the byte at column 300, row 10 of page 1 is 5

#### Scenario: A call with nine arguments
- **WHEN** a program copies a rectangle with `mm_rectkey`
- **THEN** the bytes equal to the key are left out and the others are copied

### Requirement: The compiler tools use a small header
`<sixsys.h>` MUST declare `mm_stash`, `mm_fetch`, `six_stat` and `six_queue` only. A program MUST include `<six.h>` or `<sixsys.h>`, not both.

#### Scenario: mcc still compiles itself
- **WHEN** `mcc` compiles its own source with `-overlay`
- **THEN** the image is the one that ran

## REMOVED Requirements

### Requirement: The self-compiled compiler runs
**Reason**: `c-toolchain` has `The tools build themselves`, which asks for more.
**Migration**: None.
