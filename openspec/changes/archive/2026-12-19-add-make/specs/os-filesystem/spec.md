# Spec Delta

## ADDED Requirements

### Requirement: stat returns a modification time
The jump table MUST gain `SYSSTAT`, which takes a path at `PATHPTR` and MUST return the file's modification time as four bytes of seconds, least significant first, at `IOBUF`, plus its size and directory flag in `SIZE` and `DFLAG`. It MUST return carry set with `ENOENT` when the path does not exist. Earlier slots MUST keep their addresses.

#### Scenario: Newer file
- **GIVEN** `a.i` written after `a.c`
- **WHEN** a program calls `SYSSTAT` for each
- **THEN** the time for `a.i` is greater than the time for `a.c`

#### Scenario: Missing file
- **WHEN** a program calls `SYSSTAT` on a path that does not exist
- **THEN** carry is set and A is `ENOENT`
