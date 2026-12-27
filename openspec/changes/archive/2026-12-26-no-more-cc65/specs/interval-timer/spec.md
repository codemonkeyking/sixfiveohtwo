# Spec Delta

## MODIFIED Requirements

### Requirement: The timer keeps to its slot
Loads of `$0897` and `$089A`–`$089F` MUST return `$00` and stores there MUST change nothing. `include/kernal.asm` and `<six.h>` MUST name the timer's registers.

#### Scenario: Unused bytes
- **WHEN** a program stores `$FF` to `$0897` and loads it
- **THEN** it reads `$00` and the timer is unchanged
