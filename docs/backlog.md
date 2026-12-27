# Proposal backlog

Queued requests for `/openspec-propose`. None of these has been planned or built. Start one by running `/openspec-propose` with its request, then remove it from this list when its change is created.

## Priority

What unblocks other items or is itself unblocked comes first, then the least complex. The sizes are estimates, made before any planning. Update this table when an item is added or removed.

| Order | Item | Size | Why here |
|---|---|---|---|
| 1 | item 1, error texts in ROM | Small | Ready: the ROM has 829 bytes free (ADR 0153) |
| 2 | item 9, more of `vi` | Medium | Needs nothing; stays within `vi` |
| 3 | item 8, quotes and `&&` | Medium | Its `$?` is there (ADR 0152); every parser of the line changes. The shell has 254 bytes free (ADR 0153), so it has to make room first |
| 4 | item 2, joystick and mouse port | Medium | Ready: the ROM has 829 bytes free (ADR 0153); new I/O registers, so the hardware design changes too |
| 5 | item 6, RAM under the ROM | Large | Needs nothing, but changes the memory map; before item 4 |
| 6 | item 13, no more cc65 | Large | Ready, as `macos-installer` is done; several decisions are open |
| 7 | item 3, serial or network port | Large | Ready: the ROM has 829 bytes free (ADR 0153); low priority, may be deferred |
| 8 | item 4, prebuilt ROM images | Medium | Last: it freezes the ROM layout, so everything that changes the ROM comes before it |

## Items

1. **Error texts in ROM.** Move the errno message table from the host into ROM. PR 7 (row 10). To decide: the texts that programs print are in the shell (`SHERRT`, ADR 0153), so whether the host's need the ROM or can use those.
2. **Joystick and mouse port.** Button and pointer input beside the keyboard. PR 11 (D5).
3. **Serial or network port.** A second transport for stdin and stdout; low priority, may be deferred. PR 12 (D6).
4. **Prebuilt ROM images.** Embed assembled kernal, monitor, shell and monext images, built by `asm`, instead of assembling at start. Last: it freezes the ROM layout. PR 13 (row 14).
6. **RAM under the ROM.** From [the memory review](review/memory.md): a soft switch that maps 12 KB of RAM over `$D000`–`$FFFF`, as the language card of an Apple II did. To decide: what happens to the kernal, the syscalls and the IRQ vector while it is on, and which program needs it. Changes `docs/memory-map.md`, `docs/hardware.md` and the hardware slides. Do it before item 4.
8. **Quotes and `&&`.** From the review of the shell: names with a space cannot be typed, and a script cannot decide (it has arguments and `$?`, whose status `&&` can use, ADR 0152). Quotes also have to protect `$`, decide how `$*` and `$@` differ, and keep a queued line from being expanded twice. The shell has 254 bytes free, 41 of them in the part that stays (ADR 0153), so make room first. It takes about 200 bytes for quotes, which every parser of the line has to know, and 150 and up for the rest.
9. **More of `vi`.** From the review of `vi`: `.` to repeat the last change, `e` `f` `t` `%`, and `d` and `c` with any motion. 669 bytes are free below its row buffers.
13. **No more cc65.** "remove all of the cc65 dependencies as we are compiling with `mcc` now". Every C example, `mcc` included, already builds inside the machine (ADR 0125), and the macOS app runs without cc65 (ADR 0150). What goes: `make cc65` and `make clib`, `lib/six/`, `crates/cc` with its cache, `-cc65` and `$SIX_CC65`, the steps in CI, `#pragma static-locals` and the like in the examples, and cc65's entries in `NOTICE` and `crates/bundle/licenses/`. What still needs it, and so comes first:
    - The start: `mcc`, `cpp`, `asm`, `cc` and `run` are C programs, and without their images nothing can compile them. To decide: commit their images, built by the last version of themselves, with a test that the sources still build the same bytes; or fetch them from a release.
    - `-build host` compiles C with cc65, and is the default with `-headless`. To decide: whether it then builds C inside the machine, or refuses it. `.asm` files keep the host assembler, which builds the ROM.
    - The tests that compare both builds of a program (`crates/examples`), or run only the one from cc65 (`xmas`, `carols`). cc65 is the check on `mcc` today; the c-testsuite and recorded results would have to replace it.
    - Speed and size: `mcc` does not optimize (`xmas` sets its scene in 18 seconds, where the build from cc65 takes 5), and the self-compiled `mcc` needs `-overlay`. Measure how long the tools take to build a program, at the machine's speed and in the tests, before and after.
    - What cc65 can do and `mcc` cannot, such as function pointers, if a program of the user's needs it.

    Needs ADRs that supersede 0071 and 0078, and changes `docs/c.md`, `docs/mini-c.md`, the README and the slides. Do it after the change `macos-installer`, whose `crates/bundle` compiles the tools with cc65.
