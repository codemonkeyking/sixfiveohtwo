# Spec Delta

## ADDED Requirements

### Requirement: Assembly of a program
`#include "name.asm"` MUST add that file to the program, in main memory, with and without overlays. The program MUST be able to call a label `F_name` through a prototype, and the file MUST be able to use the globals of the program as `GV_name` and the routines of the library.

#### Scenario: A routine in assembly
- **GIVEN** `mix.asm` with the label `F_mix`, and `int mix(char a, int b);` in the source
- **WHEN** the program calls `mix(3, 1234)`
- **THEN** it gets what the routine left in `MCAC`

#### Scenario: An edit
- **WHEN** `mix.asm` is changed after a build and the program is started in the shell
- **THEN** it is built again

### Requirement: Interrupt handlers in C
`irq_every(cycles, f)` of `<irq.h>` MUST have the timer call `f` every so many cycles until `irq_stop()`. A handler that uses `int`, `char`, globals and such functions MUST NOT change what the interrupted program computes.

#### Scenario: Work under interrupts
- **WHEN** a program that divides, multiplies and calls functions runs with a handler that does so too
- **THEN** it prints the same sum as without the handler

#### Scenario: Stopped
- **WHEN** `irq_stop()` has returned
- **THEN** the handler is not called again
