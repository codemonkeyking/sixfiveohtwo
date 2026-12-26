# Proposal backlog

Queued requests for `/openspec-propose`. None of these has been planned or built. Start one by running `/openspec-propose` with its request, then remove it from this list when its change is created.

1. **Error texts in ROM.** Move the errno message table from the host into ROM. PR 7 (row 10).
2. **Joystick and mouse port.** Button and pointer input beside the keyboard. PR 11 (D5).
3. **Serial or network port.** A second transport for stdin and stdout; low priority, may be deferred. PR 12 (D6).
4. **Prebuilt ROM images.** Embed assembled kernal, monitor, shell and monext images, built by `asm`, instead of assembling at start. Last: it freezes the ROM layout. PR 13 (row 14).
5. **Shell routines and texts out of the ROM.** From [the memory review](review/memory.md): the ROM has 27 free bytes, and about 700 hold `SYSERRT` with its texts, `SYSCOLS`, `SYSNUM8` and `SYSMATCH`, which moved there only because the shell was full. The shell has only about 300 bytes left (ADR 0145), so make room there first, for example with built-ins that become programs in `/bin`. They are documented as syscalls, and `vi` calls `SYSERRT` (ADR 0148), so say what replaces them. Do it before items 1, 2 and 3, which need ROM, and item 4, which freezes it.
6. **RAM under the ROM.** From [the memory review](review/memory.md): a soft switch that maps 12 KB of RAM over `$D000`–`$FFFF`, as the language card of an Apple II did. To decide: what happens to the kernal, the syscalls and the IRQ vector while it is on, and which program needs it. Changes `docs/memory-map.md`, `docs/hardware.md` and the hardware slides. Do it before item 4.
7. **Small tools in `/bin`.** From the review of the shell: `cp`, `head`, `wc` and `grep`, as programs, which cost the shell nothing. Today `cat a > b` copies, and there is no way to find text in files.
8. **Quotes and `&&`.** From the review of the shell: names with a space cannot be typed, and a script cannot decide (its arguments are in item 11). Needs room in the shell first (ADR 0145): about 200 bytes for quotes, which every parser of the line has to know, and 150 and up for the rest.
9. **More of `vi`.** From the review of `vi`: `.` to repeat the last change, `e` `f` `t` `%`, and `d` and `c` with any motion. 669 bytes are free below its row buffers.
11. **The special `$` parameters of `sh`.** "is there a way to check the exit status? Shell has `!?` but the shell doesn't use any of these right now", with the other common ones, and `$!` with "the same meaning as unix". All are replaced in a line as `$NAME` is (ADR 0145), and mean what they mean in `sh`:
    - `$?`: the exit status of the last command, so `echo $?` prints it. Today a program leaves its status in `EXITST` (`$AD`), and the shell only uses it to drop the queued lines after a failure, then clears it.
    - `$1` to `$9`, `$#`, `$*` and `$@`: the arguments of a script, how many there are, and all of them. `sh file a b` has to keep them for each running script, of which there can be four.
    - `$0`: the name of the shell or script.
    - `$_`: the last word of the previous command, so `cat notes.txt` and then `vi $_` opens the same file.
    - `$!`: the process number of the last background job. The shell has no background jobs, so it is empty, as in `sh` before the first one.
    - `$$` is left out, as `six` has no processes.

    To decide: the status of a pipeline (its last stage, as in `sh`), of a built-in that fails, and of a program stopped by Ctrl+C or a crash; where the arguments of a script are kept, as its record in bank 1 has 128 bytes; whether `$*` and `$@` differ at all before there are quotes (item 8); and whether `$_` is taken after wildcards are expanded, as in `sh`. Do it before the `&&` of item 8, which needs the kept status. The shell has only about 300 bytes left, so it may need room first.
13. **No more cc65.** "remove all of the cc65 dependencies as we are compiling with `mcc` now". Every C example, `mcc` included, already builds inside the machine (ADR 0125), and the macOS app runs without cc65 (ADR 0150). What goes: `make cc65` and `make clib`, `lib/six/`, `crates/cc` with its cache, `-cc65` and `$SIX_CC65`, the steps in CI, `#pragma static-locals` and the like in the examples, and cc65's entries in `NOTICE` and `crates/bundle/licenses/`. What still needs it, and so comes first:
    - The start: `mcc`, `cpp`, `asm`, `cc` and `run` are C programs, and without their images nothing can compile them. To decide: commit their images, built by the last version of themselves, with a test that the sources still build the same bytes; or fetch them from a release.
    - `-build host` compiles C with cc65, and is the default with `-headless`. To decide: whether it then builds C inside the machine, or refuses it. `.asm` files keep the host assembler, which builds the ROM.
    - The tests that compare both builds of a program (`crates/examples`), or run only the one from cc65 (`xmas`, `carols`). cc65 is the check on `mcc` today; the c-testsuite and recorded results would have to replace it.
    - Speed and size: `mcc` does not optimize (`xmas` sets its scene in 18 seconds, where the build from cc65 takes 5), and the self-compiled `mcc` needs `-overlay`. Measure how long the tools take to build a program, at the machine's speed and in the tests, before and after.
    - What cc65 can do and `mcc` cannot, such as function pointers, if a program of the user's needs it.

    Needs ADRs that supersede 0071 and 0078, and changes `docs/c.md`, `docs/mini-c.md`, the README and the slides. Do it after the change `macos-installer`, whose `crates/bundle` compiles the tools with cc65.
