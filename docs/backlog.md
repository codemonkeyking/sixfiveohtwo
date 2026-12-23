# Proposal backlog

Queued requests for `/openspec-propose`. None of these has been planned or built. Start one by running `/openspec-propose` with its request, then remove it from this list when its change is created.

3. **Double hi-res.** "a double hi-res at 640x400 mode". 640×400 at 8 bpp is 256 000 bytes, four times a 64KiB aux bank, so the mode needs a pixel depth or bank layout decision (for example 4 bpp is 128 000 bytes, still two banks), and the second hires page, the alpha blend, and HPLOT/HLINE/BCOPY need a plan for it.
4. **Error texts in ROM.** Move the errno message table from Go into ROM. PR 7 (row 10).
5. **Joystick and mouse port.** Button and pointer input beside the keyboard. PR 11 (D5).
6. **Serial or network port.** A second transport for stdin and stdout; low priority, may be deferred. PR 12 (D6).
7. **Prebuilt ROM images.** Embed assembled kernal, monitor, shell and monext images, built by `asm`, instead of assembling at start. Last: it freezes the ROM layout. PR 13 (row 14).
8. **Translate the Go code to Rust.** "big change and it might take multiple steps, translate all of the GO to Rust!" All host code in `cmd/` and `internal/`, with its tests; the 6502 assembly, the C programs and the ROM stay. Plan it as a series of changes that each leave a working simulator, for example: decide the toolchain, window, audio and test crates (ADRs 0040, 0042, 0043 and 0047 would be superseded); then the processor, checked against the cycle table and the functional test; then assembler, computer and devices, sound, monitor and file system; then the launch command and window; then Godog's features on a Rust runner, the gates and CI; and remove the Go last. To decide: whether both versions live side by side and are compared on the same inputs until the end, and how sound recordings and screenshots are shown to be identical byte for byte. `AGENTS.md`, the docs and the deck follow. It affects items 4 to 7, which would otherwise be written in Go first.
