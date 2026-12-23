# Spec Delta

## ADDED Requirements

### Requirement: C can turn sprites
`include/go65.h` MUST declare `k_sprturn(n, pic, angle)` and `k_trndraw(pic, x, y, attr)` with x and y as `int` and attr as TRNDRAW's X register, and name `TXTURNED`. Each call MUST return 0 when done and `0xFF` when refused. `k_trndraw` MUST draw nothing and return 0 for any position off the page.

#### Scenario: Turn and draw
- **GIVEN** sprite 1 is all color 9
- **WHEN** a C program calls `k_sprturn(1, 2, 32)` and `k_trndraw(2, 100, 50, 0x20)`
- **THEN** both return 0, pixel (107, 47) is `0x29` and pixel (100, 50) is unchanged

#### Scenario: Far off the page
- **WHEN** a C program calls `k_trndraw(2, 100, 300, 0)` or `k_trndraw(2, 100, -20, 0)`
- **THEN** it returns 0 and the page is unchanged

#### Scenario: Refused
- **WHEN** a C program calls `k_sprturn(32, 0, 0)`, `k_sprturn(0, 64, 0)` or `k_trndraw(64, 0, 0, 0)`
- **THEN** each returns `0xFF` and no bank changes
