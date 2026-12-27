# Design

ADR 0164 has the decision. In `asm` a name that is used and not defined yet gets an entry in the table of symbols with a flag, so `.need` costs one search a name. What pass 1 decides about each `.need` is one bit, 512 at most. While lines are left out, `asm` looks only at those that start with a dot; the packer puts a space before all other directives.

Measured in million cycles, from source to image:

| | `cpp` | `mcc` | `asm` | Image |
|---|---|---|---|---|
| `hello.c` before | 2 | 6 | 328 | 5,314 |
| `hello.c` after | 2 | 6 | 64 | 638 |
| `xmas.c` after the packing only | 910 | 608 | 1,452 | 21,848 |
| `xmas.c` after | 420 | 600 | 1,081 | 21,848 |
