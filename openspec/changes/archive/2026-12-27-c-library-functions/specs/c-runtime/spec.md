# Spec Delta

## ADDED Requirements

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
