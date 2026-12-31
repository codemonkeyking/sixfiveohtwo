# Spec Delta

## MODIFIED Requirements

### Requirement: mcc compiles its own source
mcc MUST compile the sources of both its halves, `bin/mcc.c` and `bin/mcg65.c` with the `src/mcc/` files they include, without an error, once `cpp` has preprocessed them, writing the `.asm` file beside the `.i` file.

#### Scenario: Self-compile
- **GIVEN** a root with a copy of `bin/mcc.c`, `bin/mcg65.c` and `src/mcc/` under `/stage`, and the `/lib/mcc` library
- **WHEN** the operator enters `cpp /stage/bin/mcc.c > /stage/mcc.i` and `mcc -overlay /stage/mcc.i`, and the same for `mcg65`
- **THEN** no error appears
- **AND** `/stage/mcc.asm` and `/stage/mcg65.asm` exist
