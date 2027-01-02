# Proposal backlog

Queued requests for `/openspec-propose`. None of these has been planned or built. Start one by running `/openspec-propose` with its request, then remove it from this list when its change is created.

## Priority

What unblocks other items or is itself unblocked comes first, then the least complex. The sizes are estimates, made before any planning. Update this table when an item is added or removed.

| Order | Item | Size | Why here |
|---|---|---|---|
| 1 | item 1, diplomacy and sieges for `realms` | Medium | Waits for the change `nations-game`, which builds the game |
| 2 | item 4, an accelerated mode | Medium | Asked for on 2026-12-31. Unblocked. Long turns of `ages` and `realms`, and compiling in the machine, would gain most |
| 3 | item 2, mini-C for the 68000 | Large | Unblocked: the compiler has an intermediate form, and the plan is written. No program of the machine needs it |
| 4 | item 3, a computer with a 68000 | Very large | Asked for on 2026-12-30. Unblocked, but the largest; item 2 would give it a C compiler, and it would give the code of item 2 a machine to run in |

## Items

Most items are from the review of 2026-12-27, which came after ADR 0168. Its bugs are fixed. Item 1 is what the first step of the game of nations leaves for later. Item 2 is the third step of the change `mcc-intermediate-form`. Item 3 was asked for on 2026-12-30, and item 4 on 2026-12-31.

1. **`realms`, the next steps.** The change `nations-game` plans the first step of a game of nations after *Conquer*: map, economy, armies, battles and a saved game against three realms of the machine, all at war with each other. It leaves room in the sector and the army for more.
    - **Diplomacy and sieges.** Peace, treaties and war between realms, which the machine's realms weigh too, and towns with walls that an army has to besiege. As before, use the ideas of *Conquer* and none of its code, text or numbers, because it is under the GPL.
    - **Then fleets, magic and monsters**, in a change of their own, if the game is good without them. Mail, passwords and the administrator stay out.
2. **Mini-C for the 68000.** A second half of the compiler, `mcg68`, that makes 68000 assembly of the intermediate form of `mcc` ([ADR 0206](adr/0206-a-compiler-in-two-halves.md)), for `crates/compare` to run and to put beside that of `gcc`. The machine stays a 6502. [mcc-68000.md](mcc-68000.md) is the plan: sizes, registers, calls, library, assembler, and what each record of the form becomes.
    - **In steps.** First code that keeps every value on the stack and gives the right results for all benchmarks, then registers for the tree of an expression and for `register` variables, then the numbers in `docs/processors.md`.
    - **Settle first** whether the nodes of large expressions fit in memory, and whether an `int` really stays at 16 bits, which `gcc` needs `-mshort` for.
3. **A computer with a 68000.** A second emulator in Rust, beside the 6502 one: a machine of our own in the style of the Amiga 1000 and the Mac SE/30, with a larger window, at least the colors that the 6502 machine has, and a choice of the memory sizes usual then.
    - **Share code between the two.** Crates that know nothing of the machine, such as `sound`, `video`, `clock` and `tty`, are the easy part. `window`, `keyboard`, `serial`, `osfs` and `debug` depend on `computer` or `cpu`, so find what they need from a machine and put that behind a trait. `Bus` has 16-bit addresses and the 6502's `Core`, so the 68000 needs a bus of its own: 24-bit addresses, words, and errors for odd addresses. The 6502 machine must not get slower or behave differently.
    - **A larger screen.** The window is 640×400 points now, for 80×24 text or 320×200 pixels drawn double. The Amiga 1000 had 320×200 to 640×400 (NTSC, the tallest interlaced), and the SE/30 had 512×342 in black and white. A mode of 640×400 or 640×480 holds both.
    - **At least the same colors.** That is 8 bits for each pixel, from a palette of 256 RGBA colors. It is more than either model could show, so the video device is our own design. A page of 640×480 has 307,200 bytes, which a 68000 at 8 MHz is slow to fill: consider a blitter.
    - **Memory to choose at launch.** For example 256 KB, 512 KB, 1 MB, 2 MB, 4 MB and 8 MB, with a usual default. The Amiga 1000 came with 256 KB and the SE/30 with 1 or 4 MB. A 68000 reaches 16 MB, with ROM and devices in it. Check the sizes against the manuals when planning.
    - **Decided on 2026-12-30.** It is a machine of our own, and does not have to run software of the Mac or the Amiga. Its processor is a 68000. Later ones, such as the 68010, 68020 and 68030, may follow as variants, depending on how many instructions differ. So keep the table of instructions open to them, as `Bus::CMOS` does for the 65C02, but build nothing for them yet.
    - **A flag of `six` starts it**, also decided on 2026-12-30. Without the flag, `six` starts the 6502 machine as it does now. Settle the name of the flag, and which of the other flags work for both machines.
    - **The OS is like the one of the 6502**, in the manner of Unix: a shell, files of the host mounted as `/`, and similar commands and syscalls. Its 6502 assembly cannot be taken over. Settle how much is written in 68000 assembly, and how much can wait for the mini-C of item 2 and share the C sources of the tools.
    - **The monitor follows those of the era.** Look first at what they could do, and choose from that: Motorola's TUTOR and MACSBUG, MacsBug and the small monitor in the ROM of the Mac, and ROMWack of the Amiga. Likely abilities are to show and change memory and registers, assemble and disassemble, breakpoints, single steps, a trace, search, fill and move, and a report when the processor takes an exception. Read their manuals when planning, and take ideas but no code or text.
    - **Test the processor against others.** `crates/compare` already runs yac68k as a process of its own ([ADR 0205](adr/0205-a-comparison-of-processors.md)), so its results and clocks can check ours. Look for public tests of single instructions too.
    - **In steps.** First the processor and its tests, then memory, ROM and a monitor without a window, then the screen and keys, then sound, files and an OS. Each is a change of its own. The rule that the machine stays an NMOS 6502 is about the first machine; a second one needs an ADR and a line in `AGENTS.md`.
4. **An accelerated mode.** The processor runs faster than 1.023 MHz while the rest of the machine keeps its time, as with the accelerators for the Apple ][+ and //e, such as the TransWarp card and the Zip Chip. Look at their manuals when planning: what speeds they had, how a program or a person switched them, and when they went back to 1 MHz by themselves.
    - **Not the same as `-hz`.** That flag changes the one clock of the machine, and the timer and the sound device count its cycles, so ticks come faster and tones are higher too. Here the devices need a clock of their own that stays at 1.023 MHz, and the processor gets more cycles in each of theirs. Settle what the count of cycles then means for `-cycles`, `-ticks`, `-profile` and recordings.
    - **Programs can know.** A register says how fast the processor runs, and a program can ask for normal speed or for more. That changes the I/O page, so `docs/memory-map.md`, `docs/hardware.md` and the hardware slides change with it, and it needs an ADR.
    - **What breaks, and who has to understand it.** Programs that wait for a tick of the timer should keep their pace. Those that count cycles do not: the `WAIT` of the kernal, tones made by hand with the speaker, and loops that are their own clock. Go through the games and sort them into those that are right as they are, those that need a change, and those that ask for normal speed. The accelerators slowed down for a moment when a program touched the speaker; consider the same.
    - **How to turn it on.** A flag of `six`, a command of the shell, or both, with normal speed as the default. The limits of time in the tests stay those of 1.023 MHz.
