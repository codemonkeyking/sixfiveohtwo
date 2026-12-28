# Design

ADR 0174 has the decisions.

- `dead` in `parse.c` says that the place after the last statement is not reached. `lleft` notes for each loop whether it has a `break` or `continue`.
- `into` is the one place that converts for `=`, an initializer and a struct argument, and warns.
- Names: bank 2 from `$2000` has 32 bytes for each name but those of functions, which take all of `$D000`-`$EFBF` under the ROM. A byte of hash for each function, global and variable is in main memory, so a search copies few names.
- `asm` keeps five bits of the length of a name. A name now ends with a NUL in its bank, which is compared too.
