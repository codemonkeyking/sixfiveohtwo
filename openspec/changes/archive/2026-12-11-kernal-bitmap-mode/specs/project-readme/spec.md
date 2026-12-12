# Spec Delta

## ADDED Requirements

### Requirement: README names bitmap kernal entries
The README MUST name TEXT `$FFC0`, GRAPH `$FFC3`, BCLS `$FFC6`, and HPLOT `$FFC9`. It MUST name the 320×200 8 bpp aux plane and IIe-style RAMWRT.

#### Scenario: Bitmap in the README
- **WHEN** a reader looks for kernal graphics
- **THEN** the README names GRAPH `$FFC3` and 8 bpp aux RAM
