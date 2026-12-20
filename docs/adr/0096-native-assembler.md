# 96. asm, an assembler in mini-C

Date: 2026-12-19

## Status

Accepted

## Context

After ADR 0094 `mcc` and `cpp` could be built inside the machine, but every `.asm` file, including the compiler's own output, was still assembled by the host's Go assembler (`internal/assemble`) when the shell ran it. The last host tool between C source and a runnable binary was the assembler.

## Decision

- **`asm prog.asm` writes the load image `prog`** ([ADR 0066](0066-load-images.md)): the origin as two little-endian bytes, then the bytes from the origin to the last one written. It writes `prog.tmp` and renames it over `prog` only after a clean run, as `mcc` does. The shell looks for `/bin/name` before `/bin/name.asm`, so `asm bin/cpp.asm` makes `cpp` run without the host assembler.
- **Source in mini-C** in `examples/bin/asm.c` with `examples/src/asm/{optab,sym,read,enc}.c`, built by cc65 the first time and by `mcc` after that. The `mcc` build is 25,841 bytes and needs no overlays.
- **The host's syntax and rules.** Every mnemonic and mode, labels, `name = value`, `* =` and `.org`, `.byte`, `.text`, `<`, `>` and `+offset`, `.macro`/`.endmacro` and `.include` (relative to the including file, or from the root when it starts with `/`). The zero-page rule, macro expansion and the other host quirks are copied; `enc.c` lists them and the scenarios that cover each.
- **Two passes over the file.** Pass 1 sizes lines and defines symbols; pass 2 writes bytes. The source is read 64 bytes at a time, so a file of any size fits; includes nest two deep.
- **Symbols in aux banks 2 and 3.** Bank 2 holds up to 8191 eight-byte entries chained from 1024 heads in main memory, bank 3 the names (31 characters at most). Both are hires pages, as for `mcc`.
- **The opcode table is generated** from the host's encoder maps into `optab.c`; `TestOptabMatchesAssembler` fails when a row differs.
- **Errors print `file:line: message` and write nothing.** Where the host quietly does something odd, `asm` reports it: a value that does not fit a byte (`value does not fit a byte: x`), a mode the mnemonic lacks (`unknown mnemonic`), and a write below an address already written (`origin moves backwards`). A gap after an `.org` is filled with zero bytes. Without any origin the program starts at `$0800`; the host started writing at address 0 and reported `$0800`.
- **Out of scope:** `.overlay` and `GO` print `unsupported: name`, since an image has no segments and no start request. So an overlay-mode `mcc` self-compile still needs the host assembler.

## Consequences

- C source to runnable binary needs no host tool except the first cc65 build of `mcc`, `cpp` and `asm`. The features compare the image of every example and every mini-C sample with the host assembler byte for byte, and run a `cpp` built this way against the cc65 build.
- `examples/Makefile` builds `hello` through `cpp`, `mcc` and `asm`. The hand-written hello example is `hello-world.asm`, so the `hello.asm` step writes only compiler output. The examples read `include/` through `/include` ([ADR 0097](0097-system-includes-under-slash-include.md)).
- The host assembler stays: the shell assembles `/bin/name.asm` with it, the monitor and the tests use it, and it is the reference `asm` is tested against.
- `asm` is the third large mini-C program, so it also exercises `mcc`: the self-built `asm` assembles `hello.asm` to the same image.
- Assembling takes the simulator many cycles per line; a source of mcc's own size is slow, and a later change could add a bytecode cache or a one-pass mode.
