# Spec Delta

## MODIFIED Requirements

### Requirement: C can play files
`include/six.h` SHALL name the sample registers and bind the entries as `k_wavplay`, which returns 0 or the error code, and `k_wavstop`.

#### Scenario: Whistle beside music
- **WHEN** a C program calls `k_wavplay` once and then plays notes on voice 1
- **THEN** both the file and the notes are heard
