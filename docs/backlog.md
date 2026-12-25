# Proposal backlog

Queued requests for `/openspec-propose`. None of these has been planned or built. Start one by running `/openspec-propose` with its request, then remove it from this list when its change is created.

1. **Error texts in ROM.** Move the errno message table from the host into ROM. PR 7 (row 10).
2. **Joystick and mouse port.** Button and pointer input beside the keyboard. PR 11 (D5).
3. **Serial or network port.** A second transport for stdin and stdout; low priority, may be deferred. PR 12 (D6).
4. **Prebuilt ROM images.** Embed assembled kernal, monitor, shell and monext images, built by `asm`, instead of assembling at start. Last: it freezes the ROM layout. PR 13 (row 14).
5. **Shell routines and texts out of the ROM.** From [the memory review](review/memory.md): the ROM has 27 free bytes, and about 700 hold `SYSERRT` with its texts, `SYSCOLS`, `SYSNUM8` and `SYSMATCH`, which moved there only because the shell was full. The shell has only about 300 bytes left (ADR 0145), so make room there first, for example with built-ins that become programs in `/bin`. They are documented as syscalls, and `vi` calls `SYSERRT` (ADR 0148), so say what replaces them. Do it before items 1, 2 and 3, which need ROM, and item 4, which freezes it.
6. **RAM under the ROM.** From [the memory review](review/memory.md): a soft switch that maps 12 KB of RAM over `$D000`–`$FFFF`, as the language card of an Apple II did. To decide: what happens to the kernal, the syscalls and the IRQ vector while it is on, and which program needs it. Changes `docs/memory-map.md`, `docs/hardware.md` and the hardware slides. Do it before item 4.
7. **Small tools in `/bin`.** From the review of the shell: `cp`, `head`, `wc` and `grep`, as programs, which cost the shell nothing. Today `cat a > b` copies, and there is no way to find text in files.
8. **Quotes, `$?`, `&&` and script arguments.** From the review of the shell: names with a space cannot be typed, and a script cannot decide or take arguments. Needs room in the shell first (ADR 0145): about 200 bytes for quotes, which every parser of the line has to know, and 150 and up for the rest.
9. **More of `vi`.** From the review of `vi`: `.` to repeat the last change, `e` `f` `t` `%`, and `d` and `c` with any motion. 669 bytes are free below its row buffers.
