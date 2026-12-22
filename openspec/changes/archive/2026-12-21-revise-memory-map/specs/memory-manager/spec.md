## MODIFIED Requirements

### Requirement: The memory manager refuses bad requests
A command other than `$00`–`$04`, or an `MMBANK` other than 1–3, MUST move nothing. Command `$04` with an `MMDBANK` other than 1–3 MUST move nothing. A fetch MUST NOT write main `$0800`–`$09FF` or `$D000`–`$FFFF`: bytes aimed there MUST be dropped. After any command, a load from `MMCMD` MUST return `$00` when it ran and `$FF` when it was refused.

#### Scenario: Bank 0 is refused
- **GIVEN** `MMBANK` is 0
- **WHEN** a program stores `$00` at `MMCMD`
- **THEN** no memory changes
- **AND** a load from `MMCMD` returns `$FF`

#### Scenario: Fetch does not write ROM
- **GIVEN** text bank `$0400`–`$0401` holds `$11 $22`
- **WHEN** a program fetches 2 bytes from bank 1 `$0400` to main `$CFFF`
- **THEN** main `$CFFF` is `$11`
- **AND** main `$D000` is unchanged

#### Scenario: Fetch does not write the I/O page
- **WHEN** a program fetches bank 1 bytes to main `$0870`
- **THEN** `BANKSEL` is unchanged

#### Scenario: Copy to bank 0 is refused
- **GIVEN** `MMDBANK` is 0 and bank 3 offset 0 holds `$11`
- **WHEN** a program stores `$04` at `MMCMD`
- **THEN** no memory changes
- **AND** a load from `MMCMD` returns `$FF`

### Requirement: The memory manager registers sit in the I/O page
A memory manager MUST answer at `$0880`–`$088B`: main address `MMMAIN` `$0880`/`$0881`, bank offset `MMOFF` `$0882`/`$0883`, bank `MMBANK` `$0884` (1–3), length `MMLEN` `$0885`/`$0886`, command `MMCMD` `$0887`, fill value `MMFILL` `$0888`, in-bank destination `MMDST` `$0889`/`$088A`, and destination bank `MMDBANK` `$088B` (1–3). Address registers MUST be little-endian. Each register MUST read back what was stored, and storing a register other than `MMCMD` MUST NOT move memory.

#### Scenario: Registers read back
- **GIVEN** a computer
- **WHEN** a program stores `$34` at `$0880` and `$12` at `$0881` and loads them back
- **THEN** the loads return `$34` and `$12`

#### Scenario: Destination bank reads back
- **GIVEN** a computer
- **WHEN** a program stores `$02` at `$088B` and loads it back
- **THEN** the load returns `$02`
