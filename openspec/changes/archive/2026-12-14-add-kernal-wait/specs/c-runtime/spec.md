## MODIFIED Requirements

### Requirement: go65.h binds the kernal and hardware
`include/go65.h` MUST declare a C function for every kernal entry in `include/kernal.asm`, with arguments in place of the zero-page slots. It MUST also name the soft switches, `BANKSEL`, and the memory-manager registers, and declare stash, fetch, fill, move, and copy helpers. The bindings MUST honor the kernal's clobber list, so C locals survive a call.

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
