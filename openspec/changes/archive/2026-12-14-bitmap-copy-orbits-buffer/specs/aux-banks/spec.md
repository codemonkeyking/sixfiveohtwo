## MODIFIED Requirements

### Requirement: The kernal include names the banks
`include/kernal.asm` MUST define `BANKSEL` `$D070`, the memory manager registers (`MMMAIN`, `MMOFF`, `MMBANK`, `MMLEN`, `MMCMD`, `MMFILL`, `MMDST`, `MMDBANK`) and commands (`MMSTASH`, `MMFETCH`, `MMFILLC`, `MMMOVE`, `MMCOPY`), the kernal entry `KBCOPY` `$FFF0`, and the text bank offsets `TXGLYPH` `$0400`, `TXCOLOR` `$0B80`, and `TXPAL` `$1300`.

#### Scenario: Include names the bank register
- **GIVEN** a reset processor
- **WHEN** a program uses `.include` of `include/kernal.asm` then `STA BANKSEL`
- **THEN** the assembled operand is `$D070`

#### Scenario: Include names the copy entry
- **GIVEN** a reset processor
- **WHEN** a program uses `.include` of `include/kernal.asm` then `JSR KBCOPY`
- **THEN** the assembled operand is `$FFF0`
