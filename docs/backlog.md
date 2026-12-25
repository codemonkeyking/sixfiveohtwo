# Proposal backlog

Queued requests for `/openspec-propose`. None of these has been planned or built. Start one by running `/openspec-propose` with its request, then remove it from this list when its change is created.

1. **Double hi-res.** "a double hi-res at 640x400 mode". 640×400 at 8 bpp is 256 000 bytes, four times a 64KiB aux bank, so the mode needs a pixel depth or bank layout decision (for example 4 bpp is 128 000 bytes, still two banks), and the second hires page, the alpha blend, and HPLOT/HLINE/BCOPY need a plan for it.
2. **Error texts in ROM.** Move the errno message table from Go into ROM. PR 7 (row 10).
3. **Joystick and mouse port.** Button and pointer input beside the keyboard. PR 11 (D5).
4. **Serial or network port.** A second transport for stdin and stdout; low priority, may be deferred. PR 12 (D6).
5. **Prebuilt ROM images.** Embed assembled kernal, monitor, shell and monext images, built by `asm`, instead of assembling at start. Last: it freezes the ROM layout. PR 13 (row 14).
6. **Rust port, step 7: window and speaker.** To decide: the text window would show the built-in 8×8 font and not Fyne's. It also brings what only a window has: its keys and Ctrl+C, the startup screen, and `-nosplash`. The order, crates and comparison rules are in [ADR 0133](adr/0133-port-the-host-to-rust.md). Items 3 to 5 wait for the step that ports their package, or are written twice.
7. **Rust port, step 8: features.** The feature files and the c-testsuite on a Rust runner. Needs item 6.
8. **Rust port, step 9: remove Go.** `go65` becomes the Rust program; Go, its gates and its pins go; `AGENTS.md`, the docs and the deck follow. Needs item 7.
9. **Rename the runner.** "when go is retired, we need to rename the runner. The name should be independent from the underlying language that implements it - so not rust65". Suggested name: `six`, short to type and from the project's own name. To decide: the name, and how far it reaches: the command, the `go65-*` crates, the `GO65_*` variables and the cache directory, and the cc65 target (`go65.h`, `go65sys.h`, `go65.lib`, `go65.cfg`), which C programs include. Needs item 8.
