# Spec Delta

## ADDED Requirements

### Requirement: Overlay mode goes on in the file
`mcc -overlay` MUST put the first six segments in the aux banks and up to 26 more in the image file, and calls MUST work between segments of either kind. A program that needs more than 32 segments MUST stop with `program needs more than 32 overlay segments`.

#### Scenario: More than six segments
- **GIVEN** `examples/mcc/many.c` and a segment size that gives more than six segments
- **WHEN** the operator compiles it with `-overlay` and runs it
- **THEN** the shell shows `sum 11175`
- **AND** `many.asm` holds an `.overlay 6` line

#### Scenario: Too many segments
- **WHEN** a source needs a 33rd segment
- **THEN** mcc reports `program needs more than 32 overlay segments` and leaves no output

### Requirement: Paged mode leaves the banks alone
`mcc -paged file.c` MUST write each function into a segment that stays in the image file, at most 26 of them. Loading and running the program MUST NOT write aux banks 2 and 3 except where the program does so itself. More than 26 segments MUST be the same error as in overlay mode.

#### Scenario: A paged program draws in hires
- **GIVEN** a program that plots on hires page 1 from functions in several segments and reads the pixels back
- **WHEN** it is built with `-paged` and run
- **THEN** every pixel it plotted has its color and every other byte of banks 2 and 3 is what it was before the run

#### Scenario: Built by either assembler
- **WHEN** `many.c` compiled with `-paged` runs from its `.asm` and from the image `asm` writes
- **THEN** both show `sum 11175`

### Requirement: A program reads its own image while it runs
A program with segments in the file MUST read them from the image it was started from, also after it changes directory or another image is renamed over that path. It holds one file handle while it runs, and MUST release it when `main` returns or `exit` is called.

#### Scenario: The directory changes
- **GIVEN** a paged program that changes the working directory and then calls into another segment
- **WHEN** it is run by a relative path
- **THEN** the call works

#### Scenario: The image is replaced
- **GIVEN** a paged program that renames another file over its own image and then calls into another segment
- **WHEN** it runs
- **THEN** the call runs the code of the original image

#### Scenario: Three files are left
- **WHEN** a paged program opens files until one fails
- **THEN** three opens succeed

### Requirement: A segment that cannot be read ends the program
When a program cannot open its image, find its segments there, or read one in full, it MUST print `mcc: cannot read the program's segments` and end with status 1. It MUST NOT run code from a segment that was read in part.

#### Scenario: The handle was closed
- **GIVEN** a paged program that stores the close-all command and then calls into another segment
- **WHEN** it runs
- **THEN** the message is shown and the shell prompts again
