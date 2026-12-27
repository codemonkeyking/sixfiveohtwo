# Spec Delta

## ADDED Requirements

### Requirement: The memory manager follows the switches of the RAM under the ROM
Where a command reads main memory at `$D000`–`$FFFF`, it MUST read what a load there reads. Where it writes there, it MUST write the RAM while its write switch is on and drop the bytes while it is off.

#### Scenario: Copy to the RAM and back
- **GIVEN** a program with 16 bytes at `$3000` and a store to `$080B` made
- **WHEN** it copies them to `$D000` with command 5, stores to `$0809`, copies `$D000` to `$3100` and stores to `$0808`
- **THEN** `$3100` holds the 16 bytes
