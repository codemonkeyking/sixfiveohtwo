# Spec Delta

## ADDED Requirements

### Requirement: Shared ROM routines do not depend on the shell
A routine used by more than one ROM image MUST live in the kernal or the monitor image, at a fixed address that a test pins, and MUST NOT live in the shell. The monitor and its extension MUST run with no shell present.

#### Scenario: Shared entries are fixed and in the monitor
- **WHEN** the monitor image is assembled
- **THEN** each shared entry (`HEXHI` `$F7C0`, `HEXLO` `$F7C3`, `HEXVAL` `$F7C6`, `TOUPPER` `$F7C9`) is a `JMP` into `$F000`–`$F7EF`
- **AND** the extension and the shell name the same addresses

#### Scenario: The monitor does not reach the shell
- **WHEN** the monitor source is read
- **THEN** it holds no call or jump into the shell's `$D900` table

### Requirement: Compaction does not change firmware behavior
Every published entry address (syscall table, kernal jump table, `YIELD`, monitor entry) MUST keep its address and contract, and every existing test MUST pass unchanged. The free ROM MUST NOT shrink.

#### Scenario: Free ROM does not shrink
- **WHEN** the four images are assembled
- **THEN** the bytes they use in `$D000`–`$FFFF` are no more than before this change
