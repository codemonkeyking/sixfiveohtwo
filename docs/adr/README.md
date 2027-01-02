# Architecture decision records

This is the complete list of ADRs for sixfiveohtwo. Add a row when you add a record. `AGENTS.md` says when a change needs one.

| Number | Title | Status |
| --- | --- | --- |
| [0001](0001-pin-the-toolchain-with-mise.md) | Pin the toolchain with mise | Superseded by ADR 0042 |
| [0002](0002-use-es-modules.md) | Use ES modules | Superseded by ADR 0042 |
| [0003](0003-separate-the-processor-from-the-repl.md) | Separate the processor from the REPL | Accepted |
| [0004](0004-node-test-and-cucumber.md) | Use node:test for units and Cucumber for behavior | Superseded by ADR 0042 |
| [0005](0005-track-instruction-cycles.md) | Track a cumulative instruction cycle total | Accepted |
| [0006](0006-require-pull-request-checks.md) | Require pull-request checks, and lint with JSLint | Superseded by ADR 0042 |
| [0007](0007-husky-and-coverage.md) | Enforce local checks with Husky, and require unit-test coverage | Superseded by ADR 0042 |
| [0008](0008-javascript-hex-monitor.md) | Replace the execute REPL with a JavaScript hex monitor | Superseded by ADR 0033 |
| [0009](0009-stack-rts-brk-and-go.md) | Stack, RTS, BRK, and in-memory GO | Accepted |
| [0010](0010-host-file-memory-images.md) | Host-file memory images | Accepted |
| [0011](0011-carry-and-relative-branches.md) | Carry flag and relative branches | Accepted |
| [0012](0012-overflow-flag-branches-and-nop.md) | Overflow, remaining flag branches, and NOP | Accepted |
| [0013](0013-absolute-addressing-and-binary-adc-sbc.md) | Absolute addressing and binary ADC/SBC | Accepted |
| [0014](0014-split-cpu-instruction-modules.md) | Split CPU instruction modules | Accepted |
| [0015](0015-commitlint-commit-messages.md) | Lint commit messages with commitlint | Superseded by ADR 0042 |
| [0016](0016-index-register-load-store.md) | Index registers and LDX/LDY/STX/STY | Accepted |
| [0017](0017-indexed-load-store.md) | Indexed and indirect load/store | Accepted |
| [0018](0018-arithmetic-and-binary.md) | Arithmetic and binary instructions | Accepted |
| [0019](0019-clear-set-and-transfers.md) | Clear, set, and register transfers | Accepted |
| [0020](0020-jmp-jsr-stack-rti.md) | JMP, JSR, stack push/pull, and RTI | Accepted |
| [0021](0021-character-memory.md) | Packed 80×24 character memory | Superseded by ADR 0023 |
| [0022](0022-foreground-background-nibbles.md) | Foreground and background color nibbles | Superseded by ADR 0023 for packing; nibbles remain |
| [0023](0023-split-glyph-and-color-planes.md) | Split glyph and color planes | Accepted |
| [0024](0024-rgba-palette-table.md) | Sixteen-entry RGBA palette | Accepted |
| [0025](0025-host-assembler-and-kernal.md) | Host assembler and high-memory text kernal | Accepted; palette write superseded by ADR 0038 |
| [0026](0026-call-from-memory.md) | Call into memory as a subroutine | Accepted |
| [0027](0027-computer-loads-kernal.md) | Computer owns kernal ROM; CPU stays blank RAM | Accepted |
| [0028](0028-computer-default-palette.md) | Computer owns the default RGBA palette | Accepted |
| [0029](0029-kernal-scroll.md) | Kernal SCROLL versus host copyRows | Accepted |
| [0030](0030-kernal-cls.md) | Kernal CLS and host terminal erase | Accepted |
| [0031](0031-kernal-plot.md) | Kernal PLOT sets the write cursor | Accepted |
| [0032](0032-kernal-rscroll.md) | Kernal RSCROLL moves the page down | Accepted |
| [0033](0033-resident-hex-monitor.md) | Resident hex monitor in upper memory | Accepted |
| [0034](0034-firmware-owned-monitor-session.md) | Firmware-owned monitor session | Accepted |
| [0035](0035-break-from-go.md) | Break from GO back to the monitor | Accepted |
| [0036](0036-monitor-disassemble.md) | Monitor disassemble through host listing | Accepted |
| [0037](0037-monitor-assemble.md) | Monitor assemble through host encode | Accepted |
| [0038](0038-kernal-color-and-palette.md) | Kernal SETCOL, GETCOL, SETPAL, GETPAL | Accepted |
| [0039](0039-kernal-rnd.md) | Kernal RND from a zero-page seed | Accepted |
| [0040](0040-pin-go-with-mise.md) | Pin Go with mise | Superseded by ADR 0042 |
| [0041](0041-assembler-go.md) | Assembler GO after encode | Accepted; Node assembler superseded by ADR 0042 |
| [0042](0042-go-only-host.md) | Go is the only host | Superseded by ADR 0133 |
| [0043](0043-godog-features.md) | Godog runs restored Gherkin features | Superseded by ADR 0141 and ADR 0142 |
| [0044](0044-go65-argv.md) | go65 parses help flags and assembly files | Accepted |
| [0045](0045-cpu-store-hook.md) | CPU store hook for memory-mapped devices | Accepted |
| [0046](0046-golangci-lint-go127.md) | Pin golangci-lint that can typecheck Go 1.27 | Superseded by ADR 0142 |
| [0047](0047-fyne-text-window.md) | Fyne text window for glyph RAM | Superseded by ADR 0140 and ADR 0142 |
| [0048](0048-masswerk-nmos-cycles.md) | Pin NMOS instruction cycles to the masswerk MOS tables | Accepted |
| [0049](0049-documented-asm-includes.md) | Documented assembly sources, includes, and named constants | Accepted |
| [0050](0050-kernal-word-wrap.md) | Kernal WRAP word-wraps a text block | Accepted |
| [0051](0051-banked-8bpp-bitmap.md) | Banked 8 bpp bitmap with IIe-style aux RAM | Accepted |
| [0052](0052-kernal-hline.md) | Kernal HLINE copies a scanline onto aux | Accepted |
| [0053](0053-kernal-umul-smul.md) | Kernal UMUL and SMUL | Accepted |
| [0054](0054-kernal-div-sqrt-foval.md) | Kernal UDIV, SDIV, USQRT, and FOVAL | Accepted |
| [0055](0055-headless-linux-ci.md) | Install Fyne build headers in Linux CI | Superseded by ADR 0142 |
| [0056](0056-per-job-ci-caches.md) | Per-job Go caches in CI, seeded from main | Accepted |
| [0057](0057-nmos-decimal-mode.md) | NMOS decimal mode for ADC and SBC | Accepted |
| [0058](0058-project-openspec-skills.md) | Commit the OpenSpec skills and install the CLI in cloud sessions | Accepted |
| [0059](0059-resident-vi-editor.md) | Resident vi-style editor at $E400 with an aux gap buffer | Accepted |
| [0060](0060-vi-paging-and-replace-mode.md) | Paging, word motions, replace mode, yanks, and counts in the resident editor | Accepted |
| [0061](0061-cout-return-and-backspace.md) | COUT treats Return and Backspace as cursor moves | Accepted |
| [0062](0062-monitor-assemble-and-run-files.md) | Monitor A and RUN assemble host .asm files | Superseded by ADR 0082 |
| [0063](0063-monitor-extension-rom.md) | Monitor extension ROM at $D000 and request byte $93 | Accepted |
| [0064](0064-rom-above-d000.md) | Video tables low, I/O page at $D000, and read-only ROM from $D100 | Superseded by ADR 0105 |
| [0065](0065-lightweight-os.md) | A Linux-style OS shell in ROM over a mounted host directory | Accepted |
| [0066](0066-load-images.md) | Memory images carry a 2-byte load address | Accepted |
| [0067](0067-aux-video-banks.md) | Three aux video banks and a memory manager | Accepted |
| [0068](0068-standard-io-redirection-and-pipes.md) | A standard-I/O port, shell redirection, and pipes through temp files | Accepted |
| [0069](0069-bitmap-copy.md) | A bank-to-bank copy and BCOPY | Accepted |
| [0070](0070-bitmap-alpha-blend.md) | The shown hires page is blended over the other page by palette alpha | Accepted |
| [0071](0071-cc65-c-programs.md) | Compile C with a pinned cc65 build and a go65 target | Superseded by [0159](0159-no-more-cc65.md) |
| [0072](0072-kernal-wait.md) | Kernal WAIT counts cycles in jiffies | Accepted |
| [0073](0073-hires-font.md) | An 8×8 hires font in text bank 1 and a kernal HCHAR | Accepted |
| [0074](0074-kernal-names-four-characters.md) | Kernal and zero-page names have four or more characters | Superseded by ADR 0124 |
| [0075](0075-real-time-clock.md) | A real-time clock in the I/O page | Accepted |
| [0076](0076-kernal-line.md) | A kernal LINE for hires lines | Accepted |
| [0077](0077-dev-standard-streams.md) | A virtual /dev with the standard streams | Accepted |
| [0078](0078-cache-compiled-c.md) | A host cache for compiled C programs | Superseded by [0159](0159-no-more-cc65.md) |
| [0079](0079-opt-in-hardware-brk.md) | An opt-in hardware BRK | Accepted |
| [0080](0080-path-aware-local-gates.md) | Local commit gates follow the staged files | Accepted; its table superseded by ADR 0142 |
| [0081](0081-path-aware-ci.md) | Pull request checks follow the changed files | Accepted; its table superseded by ADR 0142 |
| [0082](0082-minimal-monitor-without-file-commands.md) | The monitor has no file commands | Accepted |
| [0083](0083-confine-c-includes.md) | A C build may read only the mounted root and the toolchain's headers | Accepted |
| [0084](0084-headless-mode-and-screenshots.md) | Headless mode and PNG screenshots | Accepted |
| [0085](0085-rename-syscall.md) | Rename syscall with the destination in IOBUF | Accepted |
| [0086](0086-mini-c-compiler.md) | Mini-C compiler | Accepted |
| [0087](0087-mini-c-operators-and-if.md) | Mini-C operators, the conditional expression, and if/else | Accepted |
| [0088](0088-mini-c-loops-switch-and-pointers.md) | Mini-C assignment operators, pointers, loops, and switch | Accepted |
| [0089](0089-mini-c-types-and-data.md) | Mini-C types, arrays, structs, and globals | Accepted |
| [0090](0090-mini-c-self-hosting-groundwork.md) | Mini-C self-hosting groundwork | Accepted |
| [0091](0091-mini-c-overlays.md) | Mini-C code overlays and fused helpers | Accepted |
| [0092](0092-c-testsuite.md) | Test mini-C against c-testsuite | Accepted |
| [0093](0093-mini-c-preprocessor.md) | A separate preprocessor for mini-C | Accepted |
| [0094](0094-compile-cpp-with-mcc.md) | mcc compiles cpp | Accepted |
| [0095](0095-make-and-the-shell-queue.md) | make, a shell command queue, and exit status | Accepted |
| [0096](0096-native-assembler.md) | asm, an assembler in mini-C | Accepted |
| [0097](0097-system-includes-under-slash-include.md) | System includes read as /include inside the machine | Accepted |
| [0098](0098-clear-restores-the-text-palette.md) | clear restores all 16 text palette slots | Accepted |
| [0099](0099-file-device.md) | A file device on the I/O page | Accepted |
| [0100](0100-native-exec-build.md) | cc and run: building sources inside the machine | Accepted |
| [0101](0101-shell-parses-pipelines.md) | The shell parses pipelines and redirects in 6502 code | Accepted |
| [0102](0102-faster-local-gates.md) | Faster test and Godog gates | Superseded by ADR 0142 |
| [0103](0103-hardware-design.md) | A paper hardware design settles the memory map | Accepted |
| [0104](0104-hardware-design-follows-the-memory-map.md) | The hardware design follows the memory map | Accepted |
| [0105](0105-io-page-low-and-rom-from-d000.md) | I/O page low, programs from $0A00, and ROM from $D000 | Accepted |
| [0106](0106-shell-queue-in-bank-1.md) | The shell queue lives in text bank 1 | Accepted |
| [0107](0107-bank-lines-in-6502.md) | Bank lines run in 6502 from free ROM | Accepted |
| [0108](0108-image-loader-in-6502.md) | Images load through a 6502 loader and the file device | Accepted |
| [0109](0109-shared-rom-routines.md) | Shared ROM routines live in the monitor at fixed addresses | Accepted |
| [0110](0110-shell-in-bin.md) | The shell is /bin/sh, resident at `$BB00` | Accepted |
| [0111](0111-more-dev-entries.md) | /dev gains null, zero, tty, rtc and random | Accepted |
| [0112](0112-tty-reads-the-keyboard.md) | /dev/tty reads the keyboard | Accepted |
| [0113](0113-interval-timer-and-irq.md) | An interval timer and the maskable IRQ | Accepted |
| [0114](0114-sound-device.md) | A square-wave sound device and a power-on beep | Accepted |
| [0115](0115-second-sound-voice.md) | A second square-wave voice | Superseded by ADR 0121 |
| [0116](0116-block-copy-and-print.md) | Block copies, rectangles and block printing | Accepted |
| [0117](0117-record-video-with-ffmpeg.md) | Record a run as a video with ffmpeg | Accepted |
| [0118](0118-hires-shapes.md) | Hires shapes, filled and outlined | Accepted |
| [0119](0119-packed-sprites.md) | Packed 4-bit sprites | Accepted |
| [0120](0120-turned-sprites.md) | Turned sprites are rendered to stored pictures | Accepted |
| [0121](0121-c64-like-sound.md) | A C64-like sound device | Accepted |
| [0122](0122-play-wav-files.md) | The sound device plays .wav files by itself | Accepted |
| [0123](0123-mcc-kernal-bindings.md) | The kernal from mini-C | Accepted |
| [0124](0124-names-of-any-length.md) | Assembler names have any length | Accepted |
| [0125](0125-mini-c-builds-everything.md) | Mini-C builds the largest programs | Accepted |
| [0126](0126-play-mp3-files.md) | The sound device decodes MP3 files | Accepted; its decoder superseded by ADR 0136 |
| [0127](0127-ls-in-columns.md) | ls prints columns from names kept in bank 1 | Accepted |
| [0128](0128-shell-wildcards.md) | The shell expands wildcards before it runs a line | Accepted |
| [0129](0129-startup-screen.md) | A startup screen that the host types into the shell | Accepted |
| [0130](0130-segments-in-the-image-file.md) | Program segments that stay in the image file | Accepted |
| [0131](0131-page-some-functions.md) | A pragma that pages some functions, and songs in a data file | Accepted |
| [0132](0132-xmas-loads-its-scene.md) | xmas loads its scene from a file | Accepted |
| [0133](0133-port-the-host-to-rust.md) | Port the host to Rust, side by side with Go | Superseded by ADR 0142 |
| [0134](0134-rust-processor-core-and-bus.md) | The Rust processor is a core and a bus | Accepted |
| [0135](0135-rust-assembler-and-display.md) | The Rust assembler and display need no crates and read as Go | Accepted |
| [0136](0136-rust-sound-and-nanomp3.md) | Sound in Rust, with nanomp3 as the decoder | Accepted |
| [0137](0137-rust-computer-and-devices.md) | The Rust computer is a processor whose bus is the devices | Accepted |
| [0138](0138-rust-files-session-and-c.md) | Files, the session and C in Rust | Accepted |
| [0139](0139-rust-headless-program.md) | The headless program in Rust, compared by whole runs | Accepted |
| [0140](0140-rust-window-and-speaker.md) | The window and the speaker in Rust, with JetBrains Mono | Accepted |
| [0141](0141-rust-feature-runner.md) | The features and the c-testsuite on the Rust host, with a reader of our own | Accepted |
| [0142](0142-rust-is-the-only-host.md) | Rust is the only host | Accepted |
| [0143](0143-name-the-runner-six.md) | The runner is named `six`, with no aliases for `go65` | Accepted |
| [0144](0144-second-part-of-the-shell.md) | The shell has a second part that programs overwrite | Accepted |
| [0145](0145-shell-comforts.md) | Completion, history, variables, scripts and `>>` in the shell | Accepted |
| [0146](0146-vi-search-replace-undo.md) | Search, replace and undo in vi | Accepted |
| [0147](0147-santa-rides-the-last-train.md) | Santa rides the last train of `xmas` | Accepted |
| [0148](0148-refreshed-examples.md) | Examples use what the machine has, and some stay simple | Accepted |
| [0149](0149-icon-on-the-dock-tile.md) | An icon drawn by code, on a view in the Dock tile | Accepted |
| [0150](0150-an-app-for-macos.md) | An app for macOS, with the examples in Documents | Accepted |
| [0151](0151-commands-in-bin.md) | Commands of the shell as programs of `/bin` | Accepted |
| [0152](0152-special-parameters-of-the-shell.md) | The special parameters of the shell: `$?`, `$1`, `$_` and the others | Accepted |
| [0153](0153-shell-routines-out-of-the-rom.md) | Routines and texts of the shell leave the ROM | Accepted |
| [0154](0154-errors-by-number.md) | The host reports errors by number | Accepted |
| [0155](0155-vi-operators-and-repeat.md) | Operators with any motion, and repeat, in vi | Accepted |
| [0156](0156-quotes-and-lists.md) | Quotes and lists in the shell | Accepted |
| [0157](0157-joystick-and-mouse.md) | A joystick and mouse port, driven by the window | Accepted |
| [0158](0158-ram-under-the-rom.md) | RAM under the ROM, mapped in by two switches | Accepted |
| [0159](0159-no-more-cc65.md) | C is built inside the machine only, by tools whose images are committed | Accepted |
| [0160](0160-serial-port.md) | A serial port on TCP, off by default | Accepted |
| [0161](0161-prebuilt-rom-image.md) | The ROM is a committed image, built by the machine's own assembler | Accepted |
| [0162](0162-function-pointers.md) | Function pointers in mini-C are two bytes, with stubs for segments | Accepted |
| [0163](0163-macos-in-ci.md) | A check on macOS that is not required, and actions named by commit | Accepted; when `macos` runs superseded by 0197 |
| [0164](0164-programs-get-what-they-use.md) | Programs get what they use of a library, by `.need` in both assemblers | Accepted |
| [0165](0165-build-then-run-the-line-again.md) | After a native build the shell runs the typed command again | Accepted |
| [0166](0166-a-heap-for-c.md) | A heap for C behind the program, and streams without buffers for the screen | Accepted |
| [0167](0167-lunar-new-year-card.md) | A Lunar New Year card whose drawing calls its music | Accepted |
| [0168](0168-a-railroad-game.md) | A railroad game in C, with one search for persons, computers and engines | Accepted |
| [0169](0169-both-assemblers-refuse-alike.md) | Both assemblers refuse the same lines | Accepted |
| [0170](0170-edited-includes-build-again.md) | A program is built again after an edit of what it includes | Accepted |
| [0171](0171-names-keep-their-length.md) | A name keeps the length of its first use | Accepted |
| [0172](0172-branches-that-grow.md) | Branches that grow | Accepted |
| [0173](0173-smaller-mini-c-code.md) | Smaller code from mini-C | Accepted |
| [0174](0174-frames-names-and-structs-by-value.md) | Large frames, longer names and structs by value | Accepted |
| [0175](0175-progress-of-a-build.md) | Progress of a build | Accepted |
| [0176](0176-profile-and-pictures-at-ticks.md) | A profile, and pictures at ticks | Accepted |
| [0177](0177-assembly-and-interrupts-in-c-programs.md) | Assembly and interrupt handlers in C programs | Accepted |
| [0178](0178-a-player-for-tunes.md) | A player for tunes, and abc notation | Accepted |
| [0179](0179-fast-hires-text.md) | Fast text on the hires pages | Accepted |
| [0180](0180-pictures-panels-and-outlines.md) | Libraries for pictures, panels and outlines | Accepted |
| [0181](0181-track-has-one-owner.md) | Track in rails has one owner, and others pay to use it | Accepted |
| [0182](0182-rails-in-segments-and-saved-games.md) | rails is in segments, and a saved game is its memory | Accepted |
| [0183](0183-tests-in-the-machine.md) | Tests in C and assembly run in the machine | Accepted |
| [0184](0184-start-jobs-without-a-runner-again.md) | Jobs without a runner start again | Accepted |
| [0185](0185-blocks-in-the-shell.md) | Blocks in the shell: `if` and `for` | Accepted |
| [0186](0186-sort-and-diff.md) | `sort` and `diff` in C, with the texts of `diff` in the banks | Accepted |
| [0187](0187-debugger-in-the-monitor.md) | Breakpoints, steps and names in the monitor, which the host runs | Accepted |
| [0188](0188-mouse-in-vi-and-gamepads.md) | A wheel, a mouse that types a key, and gamepads through `gilrs` | Accepted |
| [0189](0189-a-build-has-its-own-queue.md) | A build has a queue of its own, and what follows the command waits | Accepted |
| [0190](0190-coverage-of-c-and-assembly.md) | Coverage of C and assembly: `six -coverage`, and lines from `mcc -g` | Accepted |
| [0191](0191-a-debugger-for-c.md) | A debugger for C, `dbx`, and variables from `mcc -g` | Accepted |
| [0192](0192-an-editor-debugs-a-program.md) | An editor debugs a program: `six -debug`, with JSON of our own | Accepted |
| [0193](0193-no-sleep-against-races.md) | No sleep against a race, in tests and in the code | Accepted |
| [0194](0194-tests-that-show-how-far-they-are.md) | Tests that show how far they are, and build what they share once | Accepted |
| [0195](0195-a-game-of-falling-blocks.md) | A game of falling blocks with a look of its own | Accepted |
| [0196](0196-chess-against-the-machine.md) | Chess against the machine, with moves and search in assembly | Accepted |
| [0197](0197-macos-check-when-needed.md) | The check on macOS runs when a change can matter to it | Accepted |
| [0198](0198-a-card-for-every-lunar-year.md) | A card for every lunar year, from a table, with animals as data | Accepted |
| [0199](0199-a-strict-check-of-the-specs.md) | A strict check of the specs, as a fourth gate | Accepted |
| [0200](0200-sudoku-with-a-solver-that-reasons.md) | Sudoku with a solver that reasons, and grades and hints from its steps | Accepted |
| [0201](0201-a-port-to-a-model-railroad.md) | A port to a model railroad, for DCC packets and for LocoNet | Accepted |
| [0202](0202-rules-for-a-model-railroad.md) | Rules for a model railroad | Accepted |
| [0203](0203-faster-code-from-mini-c.md) | Faster code from mini-C, with register variables in zero page | Accepted, superseded in part by 0206 |
| [0204](0204-a-game-of-nations.md) | A game of nations against realms of the machine | Superseded by ADR 0209 |
| [0205](0205-a-comparison-of-processors.md) | A comparison of processors, with a 65C02 that only a bus can ask for | Accepted |
| [0206](0206-a-compiler-in-two-halves.md) | A mini-C compiler in two halves, with an intermediate form between them | Accepted |
| [0207](0207-a-game-of-cities-and-discoveries.md) | A game of cities and discoveries against a people of the machine | Accepted |
| [0208](0208-four-peoples-battles-and-roads.md) | Four peoples, battles to watch, and roads in `ages` | Accepted |
| [0209](0209-retire-the-game-of-nations.md) | Retire the game of nations | Accepted |
