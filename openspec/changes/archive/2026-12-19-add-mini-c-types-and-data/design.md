# Design

## Context

Today a type is one byte (base plus 4 per `*`), every value is 16 bits in `MCAC`, locals are 2-byte slots, and the output has code, library includes and strings only (ADR 0086–0088). The `.byte` directive is the only data directive the assembler documents.

## Goals / Non-Goals

**Goals:** everything in proposal.md, still one pass, still zero page `$C0`–`$CF` only.

**Non-Goals:** `float`/`double`, `long long`, bit-fields, function pointers, struct by value in calls, `#define` and the rest of the preprocessor, and a second pass.

## Decisions

- **A type table.** A type is a handle (a byte) into `types[]`: kind (int-like, pointer, array, struct, union, void), size, signedness, the target type, element count, and for aggregates a member list. Handles 0–6 are fixed (`int`, `char`, `void`, `unsigned`, `signed char`, `long`, `unsigned long`); pointers and arrays are interned on demand. Cap 64 types. This replaces base-plus-4-per-star everywhere (`etype`, `vtype`, `pointee`, `sizeof`).
- **Longs live in two places.** The low word stays in `MCAC`; the high word is `MCHI`, a two-byte *absolute* variable in `crt.asm`, so zero page does not grow. A long is 4 bytes on the soft stack and in a frame (a call argument is 4 bytes; the callee offsets already come from sizes). Every 16-bit helper keeps working; long helpers (`MCLADD`, `MCLMUL`, `MCLDIV`, shifts, compares, `MCSEXT`/`MCZEXT` widening) use absolute temporaries too. Types narrower than long set `MCHI` only when widened by a conversion.
- **Usual conversions.** `char` and `signed char` widen to `int`; then rank is `int < unsigned < long < unsigned long`, and a mixed operation converts both sides to the higher rank. Unsigned `/ % >> < <= > >=` pick unsigned helpers (the pointer compares from ADR 0088 are the same code).
- **Storage.** A frame slot becomes a byte offset: a local is `size` bytes (aggregates rounded to even), `FS_name` still names the total, and the 250-byte frame limit stays (a larger array must be global). Globals get labels `G_name`. Initialized globals are emitted after the strings as `.byte` data; uninitialized ones add to a `bss` size and get addresses `MCEND+n`, where `MCEND` is a label at the end of the image. `crt.asm` zeroes `MCEND` for `MCBSS` bytes at start, so a re-run starts clean, and `mcc` rejects a program whose image plus bss passes `$C800`.
- **Addresses in data.** `.byte <label` and `>label` may not parse in data lines; task 1.1 checks and, only if they fail, adds a two-byte `.word` to the assembler (Go, with a test and an ADR note).
- **Constant expressions** have their own small evaluator (`const.c`): literals, enum names, `sizeof`, unary `- ~ !`, the binary operators, `?:` and parentheses over 32-bit integers. It serves array sizes, enum values, `case` labels and global initializers. A global initializer may also be a string, `&global` or an array name.
- **Aggregates.** Members are laid out in order with no padding; a union overlays them. `s.m` and `p->m` add the member offset and leave a memory lvalue, so assignment and `&` already work. `struct = struct` copies with `MCCOPY` (`memcpy` by size in `crt.asm`). Calls and returns by value are an error.
- **Declarators.** A declarator parser handles `*`, arrays and parentheses less (no function pointers) and `typedef` names. A `typedef` name is a type start, so `(type)` casts and declarations both test for it.
- **goto.** `name:` at statement start needs one token of lookahead: the statement saves the name, reads the next token, and if it is `:` defines the label, else hands the saved name to `primary`. Labels are per function (16), allocated on first mention; a label used and never defined is reported when the function ends.
- **`static`.** File-scope `static` has no effect in one source file. A `static` local is a global with a mangled label (`G_<function>_<name>`) and a function-scoped name. `extern` declares without storage and must be defined by the end of the file.
- **printf.** `stdio.asm` learns `%u`, `%x`, `%ld`, `%lu`, `%lx` over the 4-byte argument size; `%d` still takes 2 bytes.
- **Image size.** The long, aggregate and constant code adds a lot to `mcc`. After the parser work, measure the image; if it passes `$C800`, split the compiler into two programs that hand over through a temporary file (the design from ADR 0086) before continuing.
- **ADR 0089** records the type table, the long convention, the bss scheme and the assembler decision.

## Risks / Trade-offs

- [`mcc` outgrows main memory] → measured in 4.4; the split is the planned fallback and is its own task if needed.
- [Long arithmetic is slow and big] → the assembler has no conditional, so every program carries the long helpers in `crt.asm`; keep them compact and measure the size of `hello.asm` before and after.
- [A frame limit of 250 bytes] → large arrays go global; the error says so.
- [Struct by value is rejected] → matches the calling convention; pointers cover the compiler's own source.
