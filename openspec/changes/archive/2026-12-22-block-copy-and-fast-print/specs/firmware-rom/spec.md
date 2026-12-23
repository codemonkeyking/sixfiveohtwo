# Spec Delta

## MODIFIED Requirements

### Requirement: Compaction does not change firmware behavior
Every published entry address (syscall table, kernal jump table, `YIELD`, monitor entry) MUST keep its address and contract, and every existing test MUST pass unchanged. The free ROM MUST NOT shrink, except by the bytes a change adds for new firmware routines, which MUST be recorded in the free-ROM test.

#### Scenario: Free ROM does not shrink
- **WHEN** the four images are assembled
- **THEN** the bytes they use in `$D000`–`$FFFF` are no more than the free-ROM test records
