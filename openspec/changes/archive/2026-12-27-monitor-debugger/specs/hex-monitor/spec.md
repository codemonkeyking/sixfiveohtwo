# Spec Delta

## ADDED Requirements

### Requirement: BP sets breakpoints
`BP address` MUST set a breakpoint, or take it away if there is one, and then list all, as `BP` alone does. There MUST be room for 8. `G` MUST stop before the instruction at a breakpoint runs, each time it is reached, without a change to the program's memory.

#### Scenario: A breakpoint in a loop
- **GIVEN** a loop that runs twice and a breakpoint in it
- **WHEN** the operator enters `G A00`, `G` and `G`
- **THEN** the first two print `break`, and the third runs to the end

### Requirement: S and N run one instruction
`S` MUST run the next instruction of a program that has stopped, and `S address` the one there. `N` MUST do the same, but run a `JSR` until its call returns. After a stop the monitor MUST print all registers and flags, and list the instruction that comes next.

#### Scenario: Step over a call
- **GIVEN** a program that has stopped at a `JSR`
- **WHEN** the operator enters `N`
- **THEN** the program counter is behind the `JSR` and the routine has run

### Requirement: A stopped program goes on as if it had not stopped
After a breakpoint, a step, `BRK` or the limit of instructions, `G`, `S` and `N` MUST go on with the registers, the zero page, the stack, the line buffer, the timer and the memory switches that the program had, except for the cursor and the color. Memory outside the cells of the monitor that the operator changes MUST stay changed. When nothing has stopped, `S`, `N` and `G` without an address MUST be rejected.

#### Scenario: The zero page of the program
- **GIVEN** a program that has filled the zero page and stopped at a breakpoint
- **WHEN** the operator lists memory and enters `G`
- **THEN** the program finds the bytes that it wrote

### Requirement: Addresses have names
After `mon` with an assembly or C source, `@name` MUST stand for the address of a label, a C function, or a constant from `$0100` up, wherever the monitor takes an address. An unknown name MUST be rejected. `D` MUST print the label of an address before its row, and the name of an address that an instruction has after it.

#### Scenario: A listing with names
- **GIVEN** a program with `JSR add` at its label `main`
- **WHEN** the operator enters `D @main`
- **THEN** the listing has `main:` and `JSR $0A08 ; add`

### Requirement: A program of GO gets keys
While a program that `G`, `S` or `N` runs waits in `RDKEY`, the next typed key MUST go to it. When there is none and the session does not wait, the program MUST stop as at a breakpoint.

#### Scenario: A key for the program
- **GIVEN** a program at `$0A00` that calls `RDKEY`
- **WHEN** the operator enters `G A00` and types `k`
- **THEN** the program returns with `$6B` in the accumulator

## MODIFIED Requirements

### Requirement: Incomplete GO is rejected
A `G` line without an address MUST be rejected unless a program has stopped, and an `addrG` line whose address is missing MUST be rejected. Memory and registers MUST be unchanged.

#### Scenario: G without an address
- **GIVEN** a reset processor
- **WHEN** the operator enters `G`
- **THEN** the monitor reports an error
- **AND** the accumulator remains $00
- **AND** the cycle total remains 0

### Requirement: Listing and line assembly run in firmware
`D`, colon-mnemonic deposits, line-entry continuation, and hex deposits MUST be done by resident 6502 code. The only host request that they make MUST be the one for the name of an address, and `D` MUST list without an answer to it.

#### Scenario: No host request for D
- **GIVEN** a host that records YIELD requests and answers none
- **WHEN** the operator enters `D A00.A10` and `A00: LDA #01`
- **THEN** no request but 37, for names, was made
- **AND** the listing and the deposit are complete

### Requirement: The monitor has no file commands
A line that begins with `A `, `RUN`, `L`, or `S` followed by a path or range MUST be rejected as an invalid command. It MUST NOT read or write a host file, and memory and registers MUST be unchanged. `S` with one address is a step.

#### Scenario: Former file commands are rejected
- **GIVEN** a monitor session and a file `hello.asm`
- **WHEN** the operator enters `A hello.asm`, `RUN hello.asm`, `L hello.asm`, or `S A00.AFF out.bin`
- **THEN** the monitor prints `invalid command: ` and the line
- **AND** memory is unchanged and `out.bin` does not exist

#### Scenario: Bare A still examines
- **WHEN** the operator enters `A`
- **THEN** the monitor dumps the byte at `$000A`
