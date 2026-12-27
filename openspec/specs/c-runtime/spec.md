# c-runtime Specification

## Purpose

Define the `six` cc65 target: where C code and data live in memory, how a program starts and ends, and the C library for the kernal, the hardware, and the OS syscalls.

## Requirements

### Requirement: Startup passes arguments and returns to the shell
Startup MUST zero the globals without a value, set the C stack, split the text at `ARGPTR` on spaces into `argv[1..]`, and call `main(argc, argv)` with `argv[0]` set to the command word. When `main` returns, or the program calls `exit`, it MUST close open files and RTS to the shell with the low byte of `main`'s result, or of `exit`'s argument, as the exit status. A `main` that ends without a `return` MUST give 0.

#### Scenario: Echo in C
- **GIVEN** `bin/cecho.c` prints `argc` and each `argv[i]` for `i >= 1`
- **WHEN** the operator enters `cecho one two`
- **THEN** the screen shows `3 one two`
- **AND** a new prompt follows

#### Scenario: The exit status
- **GIVEN** a C program whose `main` returns 7
- **WHEN** the operator runs it and enters `echo $?`
- **THEN** the screen shows `7`

### Requirement: six.h binds the kernal and hardware
`<six.h>` MUST declare a C function for every kernal entry in `include/kernal.asm`, with arguments in place of the zero-page slots. It MUST also name the soft switches, `BANKSEL`, and the memory-manager registers, and declare stash, fetch, fill, move, and copy helpers. The bindings MUST honor the kernal's clobber list, so C locals survive a call.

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

### Requirement: Files through stdio
`fopen` with modes `r`, `w`, and `a`, and `fread`, `fwrite`, `fputc`, `fputs`, `fprintf`, `fclose`, `remove`, and `rename`, MUST work on paths inside the mounted root, and on `/dev/stdin`, `/dev/stdout`, `/dev/stderr` and `/dev/tty`, through the OS syscalls. On failure a call MUST return its C error value.

#### Scenario: Write and read back
- **WHEN** a C program writes `abc\n` to `t.txt` with `fopen`/`fputs`/`fclose`, then reads it with `fread`
- **THEN** it reads `abc\n`
- **AND** the host file `t.txt` holds `abc\n`

#### Scenario: Missing file
- **WHEN** a C program calls `fopen("nope", "r")`
- **THEN** it returns `NULL`

#### Scenario: Rename a file
- **GIVEN** a root holding `t.txt`
- **WHEN** a C program calls `rename("t.txt", "u.txt")`
- **THEN** it returns 0 and the host file `u.txt` exists while `t.txt` does not

### Requirement: C can draw hires text and read the clock
`<six.h>` MUST declare `k_hchar(unsigned x, unsigned char y, char c)` for the kernal `HCHAR` routine, and MUST name `HCHINK`, `HCHBACK`, `HCHFLAG`, `RTCSNAP`, and the seven RTC field registers.

#### Scenario: A C program draws a glyph
- **GIVEN** a C program that calls `k_hchar(8, 8, 'A')` with `HCHINK` set
- **WHEN** it is built for `six` and run on the BANKSEL hires bank
- **THEN** pixels in the 8x8 cell at (8, 8) hold `HCHINK` where the glyph has ink

#### Scenario: A C program reads the time
- **WHEN** a C program writes any value to `RTCSNAP` and reads `RTCHOUR`
- **THEN** it gets the hour of that snapshot, 0 to 23

### Requirement: C can copy, clear and print in blocks
`<six.h>` MUST declare `k_print(s)`, `k_printn(buf, len)`, `k_mcopy(dst, src, len)` and `k_mfill(dst, value, len)`, and name the rectangle registers and commands. It MUST declare `mm_rect` and `mm_rectkey`, which take the source and destination bank, offset and stride, the width and the rows, and for `mm_rectkey` the skipped color. They MUST return 0 when done and `0xFF` when refused.

#### Scenario: Draw a picture over a background
- **GIVEN** a C program with a 16 by 16 picture in an array, where 0 is see-through
- **WHEN** it calls `mm_rectkey` with source bank 0, source stride 16 and destination stride 320
- **THEN** the picture is on the page and the background shows where the picture holds 0

### Requirement: C can draw shapes
`<six.h>` MUST declare `k_oval`, `k_rect`, `k_frect`, `k_poly(pts, n, color)` and `k_fpoly(pts, n, color)`, and define `k_circle` and `k_disc`, which take one radius. Points MUST be an array of `int` pairs, X then Y. `k_fpoly` MUST supply its own work area and return 0 when done and `0xFF` when refused.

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
`<six.h>` MUST declare `k_sprput(n, src)`, `k_sprplot(n, x, y, color)` with x and y from 0 to 15, and `k_sprdraw(n, x, y, attr)` with x and y as `int` and attr as SPRDRAW's X register. Each MUST return 0 when done and `0xFF` when refused. `k_sprplot` MUST refuse an x or y above 15, and `k_sprdraw` MUST draw nothing and return 0 for any position off the page.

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
`<six.h>` MUST name the register `MMPAL`, the command `MMRECTP`, and the flip bits `SPRFLIPH` and `SPRFLIPV`.

#### Scenario: Packed copy from C
- **WHEN** a C program sets the rectangle registers and `MMPAL` and stores `MMRECTP` to `MMCMD`
- **THEN** `MMCMD` reads 0 and the pixels are on the page

### Requirement: C can turn sprites
`<six.h>` MUST declare `k_sprturn(n, pic, angle)` and `k_trndraw(pic, x, y, attr)` with x and y as `int` and attr as TRNDRAW's X register, and name `TXTURNED`. Each call MUST return 0 when done and `0xFF` when refused. `k_trndraw` MUST draw nothing and return 0 for any position off the page.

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

### Requirement: argv holds every word
`argv` MUST hold every word of the command line, up to 126 after the command word, followed by a null pointer.

#### Scenario: More than eight arguments
- **GIVEN** `bin/cecho.c`
- **WHEN** the operator enters `cecho 1 2 3 4 5 6 7 8 9 10`
- **THEN** the screen shows `11 1 2 3 4 5 6 7 8 9 10`

### Requirement: argv keeps quoted words whole
A word that the shell passes with byte 1 for a space MUST be one element of `argv`, with a space in its place.

#### Scenario: One argument with a space
- **GIVEN** a C program that prints each element of `argv` on a line
- **WHEN** the operator runs it with `'a b' c`
- **THEN** `a b` and `c` are printed, each on its own line

### Requirement: Printing from C can be redirected
`printf`, `puts` and `putchar` MUST print so that `\n` starts a new row and standard-output redirection applies.

#### Scenario: Hello in C
- **GIVEN** `examples/hello.c` calls `puts("HELLO")`
- **WHEN** the operator enters `./hello.c`
- **THEN** the screen shows `HELLO`

#### Scenario: Redirected output
- **WHEN** the operator enters `./hello.c > out.txt`
- **THEN** the host file `out.txt` holds `HELLO` and a newline

### Requirement: Programs hold only the library they use
A program built by `mcc` and `asm` MUST hold only those routines of the library that it or a routine in it uses. Including a header without using it MUST NOT change the size of the image. The buffers of the streams MUST take memory only in a program that uses `fopen`.

#### Scenario: Only a header
- **WHEN** a program includes `<stdio.h>` and does nothing
- **THEN** its image is as long as without the include

### Requirement: The library is packed from its sources
`make tools` MUST make `examples/lib/mcc/*.asm` from `examples/src/lib/*.asm`, and a test MUST fail when they do not agree.

#### Scenario: A source has changed
- **WHEN** someone changes `examples/src/lib/stdio.asm` and not `lib/mcc`
- **THEN** a test says `run make tools`

### Requirement: Lines and characters from streams
`fgetc(f)` MUST return the next byte or -1 at the end. `fgets(s, n, f)` MUST read up to `n - 1` characters through the end of the line, end them with a NUL and return `s`, or return 0 when there is nothing more.

#### Scenario: A line longer than the buffer
- **GIVEN** a file with `two and more` and a new line
- **WHEN** a program reads it with `fgets(s, 8, f)`
- **THEN** it gets `two and`, then ` more` with the new line

### Requirement: The standard streams
`stdin` MUST read what the program is given by the keyboard, a pipe or `<`, with a return as `\n`. `stdout` MUST write in order with `printf` and follow a redirect, and `stderr` MUST write to the screen in any case. Closing `stdout` or `stderr` MUST do nothing.

#### Scenario: Between a pipe and a file
- **WHEN** a program between `cat in.txt |` and `> out.txt` copies `stdin` to `stdout` and writes `done` to `stderr`
- **THEN** `out.txt` has the text of `in.txt` and the screen shows `done`

### Requirement: Memory on demand
`malloc(n)` and `calloc(n, size)` MUST return the address of a block that overlaps no other in use, the program or its globals, and `calloc` MUST clear it. They MUST return 0 when there is no room, `n * size` over 65,535 included. `free(p)` MUST make the block available again, joined with free blocks beside it, and `free(0)` MUST do nothing.

#### Scenario: Everything freed
- **GIVEN** a program that allocates 20,000 bytes, frees them, then allocates and frees 400 blocks of random sizes
- **WHEN** all of them are free
- **THEN** a block of 20,000 bytes is at the address of the first one

### Requirement: Numbers and parts of strings
`atoi` MUST read spaces, a sign and digits. `strncpy`, `strncmp` and `strrchr` MUST do what C89 says.

#### Scenario: A sign behind spaces
- **WHEN** a program prints `atoi(" \t-321")`
- **THEN** the screen shows `-321`
