# Spec Delta

## ADDED Requirements

### Requirement: C can write and draw sprites
`include/go65.h` MUST declare `k_sprput(n, src)`, `k_sprplot(n, x, y, color)` with x and y from 0 to 15, and `k_sprdraw(n, x, y, attr)` with x and y as `int` and attr as SPRDRAW's X register. Each MUST return 0 when done and `0xFF` when refused. `k_sprplot` MUST refuse an x or y above 15, and `k_sprdraw` MUST draw nothing and return 0 for any position off the page.

#### Scenario: Put and draw
- **WHEN** a C program fills a 128-byte array with `0x99` and calls `k_sprput(1, pic)` and `k_sprdraw(1, 100, 50, 0x20)`
- **THEN** both return 0 and pixel (115, 65) is `0x29`

#### Scenario: Entering from the top
- **WHEN** a C program calls `k_sprdraw(1, 100, -4, 0)`
- **THEN** pixel (100, 11) is 9 and pixel (100, 12) is unchanged

#### Scenario: Far off the page
- **WHEN** a C program calls `k_sprdraw(1, 100, 300, 0)`
- **THEN** it returns 0 and the page is unchanged

#### Scenario: Refused
- **WHEN** a C program calls `k_sprput(32, pic)` or `k_sprplot(1, 16, 0, 5)`
- **THEN** each returns `0xFF` and no sprite changes

### Requirement: C names the packed copy
`include/go65.h` MUST name the register `MMPAL`, the command `MMRECTP`, and the flip bits `SPRFLIPH` and `SPRFLIPV`.

#### Scenario: Packed copy from C
- **WHEN** a C program sets the rectangle registers and `MMPAL` and stores `MMRECTP` to `MMCMD`
- **THEN** `MMCMD` reads 0 and the pixels are on the page
