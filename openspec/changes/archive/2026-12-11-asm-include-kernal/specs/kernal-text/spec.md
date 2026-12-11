# Spec Delta

## ADDED Requirements

### Requirement: Shared kernal include documents entries and zero page
The repository MUST ship `include/kernal.asm`. That file MUST comment each kernal jump-table and RDKEY address and MUST define `=` names for those addresses and for cursor column `$24`, row `$25`, packed color `$26`, key latch `$27`, palette pointer `$0A/$0B`, and RND seed `$0C/$0D`. It MUST emit no instruction bytes.

#### Scenario: Include names CLS
- **GIVEN** a reset processor
- **WHEN** a program at `$0C00` uses `.include` of `include/kernal.asm` then `JSR KCLS`
- **THEN** the assembled JSR operand is `$FFE7`

#### Scenario: Include names packed color
- **GIVEN** a reset processor
- **WHEN** a program uses `.include` of `include/kernal.asm` then `LDA PACKCOL`
- **THEN** the assembled operand is `$26`
