# 125. Mini-C builds the largest programs

Date: 2026-12-23

## Status

Accepted

## Context

After [ADR 0123](0123-mcc-kernal-bindings.md) two C examples could not be built inside the machine. `xmas.c` was 7.5 KB too large, needed more types, globals and macros than the tools hold, and would have run at 60% of its speed. `mcc.c` needs overlays ([ADR 0091](0091-mini-c-overlays.md)), which `asm` refused because an image had no segments when it was written ([ADR 0096](0096-native-assembler.md)); the loader has since had a format that holds them ([ADR 0108](0108-image-loader-in-6502.md)). `mcc` itself, built by cc65, had 28 bytes left below the resident shell.

## Decision

- **`asm` writes extended images.** `.overlay n` sections are collected in `out.tm0` to `out.tm5` during the second pass, since main memory has no room for them, and added after the main bytes. The image is the one the host builds, byte for byte. `cc -overlay` passes the option to `mcc`, so `cc -overlay -o mcc mcc.c` builds the compiler.
- **Limits.** `cpp` holds 512 macros, the second 256 in bank 3. `mcc` holds 160 types; array lengths moved to bank 2 with the names, and a function's return type must be among the first 128.
- **Denser and faster code from `mcc`.** Operators on constants are worked out when compiled. A constant on the left changes places with the right side. Globals are read and written in place, and an element or member at a constant offset is part of the address. A local waits as a pending value, so `p->member` and `a + local` need no push. Tests and jumps are written out, 4 bytes longer than the helper call and five times faster.
- **Room for the tools.** The cc65 runtime reads files through the file device into the caller's buffer, which saves each program that opens files 1,024 bytes of buffers. The memory manager's functions left `kernal.s` for a module of their own. `mcc` does without `sprintf`.
- **`xmas.c` keeps its pictures in bank 1**: the driver rods, the hem of the curtain, and 16 of Santa's team, in the free part and in the part for turned sprites, which it does not use. The rest of its changes avoid work: stars and smoke remember where they are.

## Consequences

- Every C example builds inside the machine. `xmas` is 37,224 bytes and 3,001 of data, of the 45,312 a program may use. It shows the same pictures as the cc65 build frame for frame and is about 1% slower; a test allows 2%. It takes 18 seconds to set the scene behind the curtain, where cc65's takes 5.
- `cpp` built by `mcc` is about 36,300 bytes, with 600 to spare. The written-out tests cost it about 1,700.
- `mcc` built by cc65 has about 190 bytes to spare, so a new feature has to find its room first.
- The size of a function for an overlay is now checked at every statement. The 16-bit count could wrap round at the end of a very long one.
- Two cc65 bugs were found and avoided: the offset of a member is lost in `((char*)&p->member)[1]`, and a conditional expression with `strlen` in its target gave the wrong branch.
