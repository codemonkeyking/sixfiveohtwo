# Spec Delta

## MODIFIED Requirements

### Requirement: Sound registers
Voices 1, 2 and 3 SHALL have their registers at `$0900`, `$0910` and `$0920`: `+0` control, `+1` pulse width, `+2`/`+3` period (low byte first), `+4` attack and decay, `+5` sustain and release. The shared registers SHALL be `$0930` volume, `$0931` filter control, `$0932`/`$0933` cutoff period, `$0934` resonance and `$0935` room. Each SHALL read back as stored, volume and resonance as their low four bits. Other addresses in `$0900`–`$093F` SHALL read `$00` and ignore stores.

#### Scenario: Registers read back
- **WHEN** a program stores `$0915` to voice 2's period and `$FF` to `$0930` and `$0936`
- **THEN** `$0912` reads `$15`, `$0913` reads `$09`, `$0930` reads `$0F` and `$0936` reads `$00`
- **AND** the registers of voices 1 and 3 are unchanged

#### Scenario: The old slot is free
- **WHEN** a program stores `$FF` to each of `$08D0`–`$08DF`
- **THEN** no sound is made
