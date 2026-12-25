# Spec Delta

## RENAMED Requirements

- FROM: `### Requirement: go65.h binds the kernal and hardware`
- TO: `### Requirement: six.h binds the kernal and hardware`

## MODIFIED Requirements

### Requirement: C programs follow the memory map
A `six` program MUST load at `$0800`. Its code, data, BSS, and heap MUST stay in `$0800`–`$CFFF`. The C stack MUST grow down from `$CFFF`. The runtime's zero page MUST use `$C0`–`$FF` only. That range is free of every slot the kernal, monitor, shell, and syscalls use (all of them sit below `$C0`). The linker MUST fail a program that does not fit.

#### Scenario: Zero page stays clear
- **WHEN** a C program that calls `printf` and `malloc` runs and returns
- **THEN** `CURCOL`, `CURROW`, `PACKCOL`, `VIDMOD`, and `$A0`–`$AF` hold only values the program set through the library

#### Scenario: Too large
- **WHEN** a program's code and data pass `$CFFF`
- **THEN** compiling fails with the linker's memory-area error

### Requirement: six.h binds the kernal and hardware
`include/six.h` MUST declare a C function for every kernal entry in `include/kernal.asm`, with arguments in place of the zero-page slots. It MUST also name the soft switches, `BANKSEL`, and the memory-manager registers, and declare stash, fetch, fill, move, and copy helpers. The bindings MUST honor the kernal's clobber list, so C locals survive a call.

#### Scenario: Plot a pixel
- **WHEN** a C program calls `k_graph(); k_hplot(10, 20, 5);`
- **THEN** hires bank 2 holds `5` at offset `20*320+10`

#### Scenario: Multiply
- **WHEN** a C program calls `k_umul(300, 400)`
- **THEN** it returns `120000` as an `unsigned long`

#### Scenario: Wait
- **WHEN** a C program calls `k_wait(2)`
- **THEN** it returns after at least 34100 cycles
- **AND** its locals keep their values

### Requirement: C can draw hires text and read the clock
`include/six.h` MUST declare `k_hchar(unsigned x, unsigned char y, char c)` for the kernal `HCHAR` routine, and MUST name `HCHINK`, `HCHBACK`, `HCHFLAG`, `RTCSNAP`, and the seven RTC field registers. `lib/six/kernal.s` MUST provide `_k_hchar`.

#### Scenario: A C program draws a glyph
- **GIVEN** a C program that calls `k_hchar(8, 8, 'A')` with `HCHINK` set
- **WHEN** it is built for `six` and run on the BANKSEL hires bank
- **THEN** pixels in the 8x8 cell at (8, 8) hold `HCHINK` where the glyph has ink

#### Scenario: A C program reads the time
- **WHEN** a C program writes any value to `RTCSNAP` and reads `RTCHOUR`
- **THEN** it gets the hour of that snapshot, 0 to 23

### Requirement: C can copy, clear and print in blocks
`include/six.h` MUST declare `k_print(s)`, `k_printn(buf, len)`, `k_mcopy(dst, src, len)` and `k_mfill(dst, value, len)`, and name the rectangle registers and commands. It MUST declare `mm_rect` and `mm_rectkey`, which take the source and destination bank, offset and stride, the width and the rows, and for `mm_rectkey` the skipped color. They MUST return 0 when done and `0xFF` when refused.

#### Scenario: Draw a picture over a background
- **GIVEN** a C program with a 16 by 16 picture in an array, where 0 is see-through
- **WHEN** it calls `mm_rectkey` with source bank 0, source stride 16 and destination stride 320
- **THEN** the picture is on the page and the background shows where the picture holds 0

### Requirement: C can draw shapes
`include/six.h` MUST declare `k_oval`, `k_rect`, `k_frect`, `k_poly(pts, n, color)` and `k_fpoly(pts, n, color)`, and define `k_circle` and `k_disc`, which take one radius. Points MUST be an array of `int` pairs, X then Y. `k_fpoly` MUST supply its own work area and return 0 when done and `0xFF` when refused.

#### Scenario: Filled triangle
- **WHEN** a C program calls `k_fpoly` with three points around (100, 100)
- **THEN** it returns 0 and pixel (100, 100) holds the color

#### Scenario: Too many points
- **WHEN** a C program calls `k_fpoly` with 17 points
- **THEN** it returns `0xFF` and the page is unchanged

#### Scenario: Circle
- **WHEN** a C program calls `k_circle(100, 100, 20, 5)`
- **THEN** pixel (120, 100) is 5 and pixel (100, 100) is unchanged

### Requirement: C can write and draw sprites
`include/six.h` MUST declare `k_sprput(n, src)`, `k_sprplot(n, x, y, color)` with x and y from 0 to 15, and `k_sprdraw(n, x, y, attr)` with x and y as `int` and attr as SPRDRAW's X register. Each MUST return 0 when done and `0xFF` when refused. `k_sprplot` MUST refuse an x or y above 15, and `k_sprdraw` MUST draw nothing and return 0 for any position off the page.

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
`include/six.h` MUST name the register `MMPAL`, the command `MMRECTP`, and the flip bits `SPRFLIPH` and `SPRFLIPV`.

#### Scenario: Packed copy from C
- **WHEN** a C program sets the rectangle registers and `MMPAL` and stores `MMRECTP` to `MMCMD`
- **THEN** `MMCMD` reads 0 and the pixels are on the page

### Requirement: C can turn sprites
`include/six.h` MUST declare `k_sprturn(n, pic, angle)` and `k_trndraw(pic, x, y, attr)` with x and y as `int` and attr as TRNDRAW's X register, and name `TXTURNED`. Each call MUST return 0 when done and `0xFF` when refused. `k_trndraw` MUST draw nothing and return 0 for any position off the page.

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
