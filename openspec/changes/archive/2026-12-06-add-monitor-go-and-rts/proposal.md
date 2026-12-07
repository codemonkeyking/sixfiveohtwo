# Proposal

## Why

The monitor can deposit a routine but cannot run it. Apple IIe and C64 monitors use GO to start at an address, RTS (`$60`) to return normally, and BRK (`$00`) or an unimplemented opcode to drop back into the monitor. Without those stops, deposited hex stays dead, or GO never comes back.

## What Changes

- The monitor accepts a GO command that begins execution at a 16-bit address in memory (not from a typed opcode stream).
- GO treats the target as a subroutine: RTS returns to the monitor and restores the program counter GO saved.
- BRK (`$00`) ends GO and returns to the monitor with the program counter at the byte after BRK.
- An unimplemented opcode ends GO and returns to the monitor with the program counter on that opcode; the opcode is not executed.
- After GO ends (RTS, BRK, or unknown), the monitor prints processor state. BRK and unknown also report why GO stopped.
- The processor implements RTS (`$60`): pull a return address from the hardware stack, set PC to that address plus one, add 6 cycles.
- The processor implements BRK (`$00`) as a 1-byte stop: add 7 cycles, do not push the stack, do not read `$FFFE`/`$FFFF`.
- A reset processor has stack pointer `$FF` (page `$0100`).
- JSR is not added in this change.
- `executeBytes` still writes a supplied byte stream at PC and runs it. A stream that contains an unimplemented opcode is still rejected before any write.

## Capabilities

### New Capabilities

- `rts`: Hardware stack and the RTS instruction (`$60`) that returns from a subroutine.
- `brk`: BRK (`$00`) as a 1-byte stop that returns control to the monitor without the IRQ vector.

### Modified Capabilities

- `hex-monitor`: Add GO (`G addr` and Apple-style `addrG`) that runs memory until RTS, BRK, or an unimplemented opcode.
- `instruction-cycles`: RTS adds 6 cycles; BRK adds 7; an unimplemented opcode adds none.

## Impact

- `cpu.js` gains a stack pointer, stack push/pull for RTS, 1-byte opcodes, BRK, and a fetch-from-memory loop used by GO.
- `monitor.js` parses GO and calls that loop. It still does not treat a bare `A9 42` line as execution.
- `formatState` / `R` keep the existing fields; stack pointer is not added to the state line in this change.
- Unit tests and Cucumber cover RTS, BRK, unknown opcodes during GO, and a rejected incomplete GO.
- ADR for the public CPU additions (stack pointer, BRK, and in-memory execute).
