# Spec Delta

## ADDED Requirements

### Requirement: C can copy, clear and print in blocks
`include/go65.h` MUST declare `k_print(s)`, `k_printn(buf, len)`, `k_mcopy(dst, src, len)` and `k_mfill(dst, value, len)`, and name the rectangle registers and commands. It MUST declare `mm_rect` and `mm_rectkey`, which take the source and destination bank, offset and stride, the width and the rows, and for `mm_rectkey` the skipped color. They MUST return 0 when done and `0xFF` when refused.

#### Scenario: Draw a picture over a background
- **GIVEN** a C program with a 16 by 16 picture in an array, where 0 is see-through
- **WHEN** it calls `mm_rectkey` with source bank 0, source stride 16 and destination stride 320
- **THEN** the picture is on the page and the background shows where the picture holds 0

### Requirement: C console output is written in blocks
Output to fds 0–2 through `write()`, and so through `printf` and `puts`, MUST go to the screen or the redirected file in blocks, with the same result as before. `'\n'` MUST start a new line.

#### Scenario: Same text, on screen and in a file
- **WHEN** a C program prints `one\ntwo\n` with `printf`, first to the screen, then redirected to a file
- **THEN** the screen shows `one` and `two` on two rows
- **AND** the file holds `one\ntwo\n`

#### Scenario: Long write is faster
- **WHEN** a C program calls `write(1, buf, 74)` with a plain 74-character line
- **THEN** the call takes at most 3,000 cycles
