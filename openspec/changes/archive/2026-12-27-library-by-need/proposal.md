# Proposal

## Why

The first run of `hello.c` waits a second and that of `xmas` nine, nearly all of it in `asm`, which reads the whole library twice. And each program carries all of that library: `hello.c` is 5,314 bytes.

## What Changes

- `.need name ...` in both assemblers leaves lines out that nothing above has used.
- `make tools` packs the library of mini-C from commented sources: no comments, each routine behind a `.need`. Programs get only the routines they use.
- `fread`, the string routines, `asm`'s reader and `cpp`'s search for macros are faster. `<string.h>` has `memchr` and `strcspn`.
- A call through `MCFAR` that stays in its segment is a plain call.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `native-assembler`: `.need` and `.endneed`.
- `c-runtime`: what of the library is in a program.
- `mini-c`: `memchr` and `strcspn`.

## Impact

- `examples/src/asm`, `examples/src/lib` (new), `examples/lib/mcc`, `examples/bin/mcc.c`, `examples/bin/cpp.c`, `crates/assemble`, `crates/examples`, ADR 0164
