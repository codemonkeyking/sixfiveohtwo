# Spec Delta

## ADDED Requirements

### Requirement: The ROM holds nothing that only the shell and its commands use
The ROM MUST NOT hold the messages of the shell, or routines that only `/bin/sh` and the programs of `/bin` call to look up a message, lay out names in columns, print a number in eight columns or match a wildcard.

#### Scenario: The four routines are gone
- **WHEN** a computer is created
- **THEN** no firmware image writes the bytes at `$D870`, `$EA1C`, `$EF33` or `$FC20`
- **AND** `$D000`–`$FFFF` does not contain the text `misplaced wildcard`

## MODIFIED Requirements

### Requirement: Compaction does not change firmware behavior
Every published entry address (syscall table, kernal jump table, `YIELD`, monitor entry) MUST keep its address and contract, except `$D870`, `$EA1C`, `$EF33` and `$FC20`, which are no longer entries, and every existing test MUST pass unchanged. The free ROM MUST NOT shrink, except by the bytes a change adds for new firmware routines, which MUST be recorded in the free-ROM test.

#### Scenario: Free ROM does not shrink
- **WHEN** the four images are assembled
- **THEN** the bytes they use in `$D000`–`$FFFF` are no more than the free-ROM test records
