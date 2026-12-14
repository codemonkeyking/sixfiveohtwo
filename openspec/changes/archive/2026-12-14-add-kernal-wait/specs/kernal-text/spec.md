## MODIFIED Requirements

### Requirement: Shared kernal include documents entries and zero page
The repository MUST ship `include/kernal.asm`. That file MUST comment each kernal jump-table and RDKEY address and MUST define `=` names for those addresses, including `KWAIT` for WAIT at `$FCA8`, and for cursor column `$24`, row `$25`, packed color `$26`, key latch `$27`, video mode `$28`, HPLOT X `$12`/`$13`, RAMWRT/RAMRD/PAGE2 at `$D002`–`$D005` and `$D054`/`$D055` in the I/O page, palette pointer `$0A/$0B`, RND seed `$0C/$0D`, and WRAP text pointer `$0E`/`$0F`. It MUST emit no instruction bytes.

#### Scenario: Include names CLS
- **GIVEN** a reset processor
- **WHEN** a program at `$0800` uses `.include` of `include/kernal.asm` then `JSR KCLS`
- **THEN** the assembled JSR operand is `$FFE7`

#### Scenario: Include names packed color
- **GIVEN** a reset processor
- **WHEN** a program uses `.include` of `include/kernal.asm` then `LDA PACKCOL`
- **THEN** the assembled operand is `$26`

#### Scenario: Include names WRAP
- **GIVEN** a reset processor
- **WHEN** a program at `$A000` uses `.include` of `include/kernal.asm` then `JSR KWRAP`
- **THEN** the assembled JSR operand is `$FFCF`

#### Scenario: Include names GRAPH
- **GIVEN** a reset processor
- **WHEN** a program at `$A000` uses `.include` of `include/kernal.asm` then `JSR KGRAPH`
- **THEN** the assembled JSR operand is `$FFC3`

#### Scenario: Include names WAIT
- **GIVEN** a reset processor
- **WHEN** a program at `$0800` uses `.include` of `include/kernal.asm` then `JSR KWAIT`
- **THEN** the assembled JSR operand is `$FCA8`
