# Design

## Context

See proposal.md for the motivation. What shapes the approach:

- `mcc` is a compiler of one pass. `gen.c` writes text as the parser reads, and only holds back a little: a pending operand (`pnd`), a push (`lazy`) and a change of the value (`late`) (ADR 0091, 0173).
- `mcc` compiles itself and runs in segments of 16 KB. `rails` has about 0.5 KB of main memory left, so size counts as much as speed.
- The profile of the sieve: 20% in its own code, 18% in `MCLVW`, 9.5% in `MCPUSH`, 7% in `MCADAX`; the rest is mostly other helpers.
- The assembler has all eight branches that grow (`JCC`, `JCS`, `JMI`, ...; ADR 0172).

| Cycles | `mcc` today | One-pass code, `register` | By hand |
| --- | --- | --- | --- |
| Sieve, 1,024 flags | 1,798,577 | 264,016 | 138,812 |
| Sum of 200 bytes | 81,886 | 7,254 | 2,640 |

The middle column was written by hand as the decisions below would write it, and measured with `-profile`. It leaves out the saving of registers, a fixed cost for each call.

## Goals / Non-Goals

**Goals:** more places where a value can wait, in the scheme that is there; the same results for every program; no larger images.

**Non-Goals:**
- A syntax tree, a second pass, or a pass over the assembly.
- Choosing registers without the word `register`: the uses of a variable are not known when its first use is written.
- Turning `for` loops round. The step is read before the body, so it costs two `JMP`s, 6 cycles, each time. To move it, its text would have to be held back.
- Functions without a frame, and arguments in registers: the calling convention, which assembly of programs relies on, stays.
- `long`, multiplication and division.

## Decisions

**1. `register` decides, and `$60`–`$6F` holds the variables.** Eight slots of two bytes. The ROM, the kernal and the C library do not use these addresses, and `vi`, a program too, already changes them. Rejected: `$D8`–`$FF`, which `docs/mini-c.md` promises to assembly of the program; and choosing the first few locals, which would cost each call the saving of variables that are hardly used.

**2. The function that is called saves.** It keeps the slots it uses in its own frame and puts them back when it leaves. Recursion, calls through pointers, `MCFAR` and interrupt handlers then need nothing more. How many slots it uses is known only at its end, so the work goes into the `EN_name` routine, which is written there already for large locals (ADR 0174); it also copies `register` parameters from the stack. `E_name` leads to the counterpart of `MCLEAVE`. A slot costs some 50 cycles a call, so `register` pays for a variable used in a loop. Slots are free again at the end of their block.

**3. A byte may be in A.** A new kind of pending value: an unsigned low byte in A, with a note of what the high byte is: 0, the carry (after `ADC`), or the borrow (after `SBC`). A store to a byte takes A as it is. If an `int` is needed, a short helper makes `MCAC` from A and the carry. This keeps C's `int` arithmetic without knowing in advance how the result is used. `g_flush` writes it out, so code that does not know the new kind stays right. A signed `char` goes the old way.

**4. A comparison may be in the flags.** Next to `truth`, a pending condition names the branch that is taken when it is true. `g_skip` writes that branch; anything else makes 0 or 1 of it by way of `MCTRUE` and `MCFALSE`. `>` and `<=` swap their operands or add 1 to the constant, except at the limit of the type.

**5. Words are written in place only for `register` variables.** There a load is 2 bytes, so the code is about as long as the calls (a compare with a constant below 256: 14 bytes for 12; with a larger one, 14 for 22). For locals in the frame it would be longer, so they keep the helpers.

**6. `INC` and `DEC` only on variables.** For `*(char*)0x0900 += 1` the load and store stay, as `INC` stores twice and a device could see both. For `i++` the variable is changed first, and the pending value is "the variable less 1", which costs nothing when it is dropped.

**7. Indexing.** With a byte index and elements of 1 byte the index goes to Y. For 2 bytes it is doubled in A, so the array may have at most 128 elements. What is behind a `register` pointer uses `(reg),Y`, for members too.

**8. A note for the debugger.** `mcc -g` writes `;@r slot name type n`, or `;@q` for a parameter, which the debugger lists with a call, with the zero page address as `n`, and a constant `RS_name` with the slots that a function saves. For a caller's variable the debugger looks through the inner frames for the first that saved this slot, and else reads zero page.

**9. No option.** Two kinds of code would double what `whole.rs` has to test.

**10. Benchmarks of our own.** Eight integer programs in the manner of the Stanford set and the BYTE sieve, each with its result, its cycles and its bytes. Rejected: Dhrystone, one number for a mix that says little about what to improve; Whetstone, which needs `float`; CoreMark, made for larger machines. The programs have the word `REGISTER`, which the test replaces, to measure both ways from one source.

## Risks / Trade-offs

- [Code that reads `MCAC` or changes A or the flags without `g_flush` gives wrong results] → The random programs of `whole.rs` get `register` variables, byte arithmetic, increments and byte indexes before the code changes, and run with more seeds during the work.
- [Pending A is lost when Y or A is loaded for the other operand] → One function decides whether an operand can be reached without A; if not, the value is flushed first.
- [`mcc` outgrows its segments or its resident part, which must end below `$7800`] → Look at the sizes after each group; the new code of `mcc` is itself compiled shorter.
- [An image grows] → A test has the sizes of before; in doubt the helper stays.
- [`register` in a program where `&` is used on it stops compiling] → No source in `examples/` uses the word today.
- [`short.rs` pins the text of today's code] → Its cases change with the group that changes them, each first seen to fail.
- [Music and pictures depend on time] → `builds.rs`, `lunar.rs` and `carols.rs` check them; they run in every group.

## Migration Plan

`make tools` builds the images. The old `mcc` ignores `register`, so it can compile the new sources; the second build with itself must give the same bytes (ADR 0159). To go back, revert the commit with its images.
