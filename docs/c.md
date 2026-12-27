# C programs

The OS shell compiles and runs C with [cc65](https://cc65.github.io/) for a custom `six` target ([ADR 0071](adr/0071-cc65-c-programs.md)). C programs use the same memory map, kernal, and syscalls as `.asm` programs.

## Toolchain

`make cc65` builds the cc65 tag named by `CC65_VERSION` in the Makefile into `tools/cc65/`. It is git-ignored, and a second run does nothing. `make clib` builds the `six` runtime from `lib/six/` into `tools/cc65/six/`. `make test`, `make bdd`, and `make run` build both when needed. Building cc65 needs a host C compiler and make.

`six` finds the toolchain with `-cc65 dir`, then `$SIX_CC65`, then `tools/cc65`. A relative directory is taken from where `six` starts. When it is missing, running a `.c` file prints `path: cc65 not found: dir`.

## Running

```sh
make run          # mounts examples/ as /
/$ ./hello.c      # HELLO
/$ cecho one two  # /bin/cecho.c: 3 one two
/$ cplot          # hires XOR pattern until a key
/$ snake          # text-mode snake: arrows or WASD, Esc or q quits
/$ swarm          # hires sprite game: hold an arrow to fly (in a terminal A/D steer, S stops), space fires, Esc or q quits
/$ clock          # hires analog clock with the date and time on top; any key quits
/$ carols         # twenty Christmas songs for organ in random order; any key quits
/$ xmas           # hires Christmas tree with sprite ornaments and smoke, mountains and a turning sky; a gift train pulls in to a recorded whistle, then the same songs, and Santa flies past; any key quits
/$ xmas -n 1      # the same with one song by chance, 1 to 20
```

A path ending in `.c` is compiled and run. A bare name looks for `/bin/name`, then `/bin/name.asm`, then `/bin/name.c`. Each run compiles the file again, in a temporary host directory, so nothing is written beside the source. `#include "..."` resolves from the source's directory. A compile or link error prints `path: <first error line>`, and memory stays unchanged. `<`, `>`, and `|` work as for any command.

## Memory

| Range | Use |
| --- | --- |
| `$00C0`–`$00FF` | cc65 runtime zero page (`sp`, `ptr1`…, `sreg`, …); reserved for C |
| `$07FE`–`$07FF` | load address in the image file (`00 08`) |
| `$0A00`–… | startup, code, read-only data, data, BSS |
| … – `$C7FF` | heap (`malloc`), from the end of BSS up |
| `$C800`–`$CFFF` | C stack (2 KiB), down from `$CFFF` |

The linker fails a program that does not fit. Kernal scratch `$00`–`$09` and the syscall slots `$A0`–`$AF` are below `$C0`, so kernal calls never clobber C state.

## Startup and exit

The shell JSRs `$0A00`. Startup zeroes BSS, sets the C stack, runs constructors, and calls `main(argc, argv)`. `argv[0]` is the command word, and `argv[1..]` are the words after it, split on spaces: every word of the line, up to 126. The table is at `$0700` ([ADR 0128](adr/0128-shell-wildcards.md)). When `main` returns, or the program calls `exit`, destructors close every open file and the program RTSes to the shell. The exit status is ignored.

## Console and files

- `printf`, `puts`, `putchar`, and the `stdout`/`stderr` streams write through PRINTN, in blocks. `'\n'` starts a new row, and `>` redirection applies.
- `stdin` reads a line with echo and Backspace. Ctrl+D on an empty line is end of file. Redirected input (`<`, `|`) is read without echo.
- `<conio.h>`: `cputc`, `cputs`, `cprintf`, `gotoxy`, `wherex`, `wherey`, `clrscr`, `textcolor`, `bgcolor` (4-bit nibbles of `PACKCOL`), `kbhit`, and `cgetc` (Return becomes `'\n'`). `kbhit` sees keys latched at a frame (`k_frame()`).
- `fopen` with `r`, `w`, or `a`, plus `fread`, `fwrite`, `fgets`, `fputs`, `fprintf`, `fclose`, and `remove`, work on paths in the mounted root through the syscalls. Up to four files can be open at once.
- On failure, `errno` holds a cc65 `<errno.h>` constant (`ENOENT`, `EACCES`, …), and `_oserror` holds the OS code (`2`, `13`, …).

## six.h

`#include <six.h>` declares the following, for cc65 and, but for `six_sys`, for the mini-C compiler in the machine ([mini-c.md](mini-c.md), [ADR 0123](adr/0123-mcc-kernal-bindings.md)):

- `k_` functions for every kernal entry: `k_cls`, `k_plot(x, y)`, `k_chrout`, `k_cout`, `k_setcol`, `k_setpal(slot, rgba)`, `k_rnd`, `k_rdkey`, `k_wait(jiffies)`, `k_graph`, `k_text`, `k_bcls`, `k_bcopy`, `k_hplot(x, y, c)`, `k_hline(x, y, src, len)`, `k_line(x0, y0, x1, y1, c)`, `k_hchar(x, y, c)` (hires font glyph; ink in `HCHINK`, `HCHBACK`, `HCHFLAG`), `k_foval(x, y, rx, ry, c)` and `k_oval` (filled and outlined oval), `k_disc(x, y, r, c)` and `k_circle` (the same with one radius), `k_frect(x0, y0, x1, y1, c)` and `k_rect`, `k_fpoly(pts, n, c)` and `k_poly` (`pts` is an array of `int` pairs; `k_fpoly` returns `0xFF` for more than 16 points), `k_sprput(n, src)`, `k_sprplot(n, x, y, c)` and `k_sprdraw(n, x, y, attr)` (write a whole 16×16 4-bit sprite, one of its pixels, and draw it; `attr` is the palette row times 16 plus `SPRFLIPH` and `SPRFLIPV`; each returns `0xFF` when refused, [ADR 0119](adr/0119-packed-sprites.md)), `k_sprturn(n, pic, angle)` and `k_trndraw(pic, x, y, attr)` (render a sprite turned by `angle`/256 of a turn into one of 64 pictures, once, then draw it where the sprite would be; both return `0xFF` for a bad number, [ADR 0120](adr/0120-turned-sprites.md)), `k_wrap(s, x, y, last)`, `k_print(s)` and `k_printn(buf, len)` (print in blocks; `'\n'` starts a line), `k_mcopy(dst, src, len)` and `k_mfill(dst, value, len)` (main memory in one step), `k_umul`, `k_smul`, `k_udiv`, `k_sdiv`, `k_usqrt`. The real-time clock registers are named `RTCSNAP`, `RTCYEARL`, `RTCYEARH`, `RTCMONTH`, `RTCDAY`, `RTCHOUR`, `RTCMIN`, and `RTCSEC`. The interval timer's registers are `TMRCTL`, `TMRSTAT`, `TMRPER`, `TMRCNT`, `TMRCNTH`, `TMRHALT`, and `TMRVEC`; set `TMRPER`, store `TMRRUN` to `TMRCTL`, and store to `TMRHALT` to sleep until a tick. Interrupt handlers cannot be written in C. It also declares `k_frame()`, a BRK that shows the page and latches a key.
- Registers by name, such as `TMRPER` and, for sound, `SNDPER` and `SNDCTL` (`SNDPER = 2325; SNDCTL = SNDON;` plays 440 Hz, and `SNDCTL = SNDPUL;` lets it fade). There are three voices with envelopes, a filter and a volume; [kernal.md](kernal.md#sound--0900) lists the registers ([ADR 0121](adr/0121-c64-like-sound.md)). `JOYSTK`, `JOYHIT`, `MOUX` and the like are the joystick and the mouse of a window ([kernal.md](kernal.md#joystick-and-mouse--08e0)).
- Recorded sound: `k_wavplay("whistle.mp3")` starts a `.wav` or MP3 file and returns 0, or an error code such as `OS_ENOENT` or `OS_EINVAL`. The file plays to its end by itself while the program goes on, and `SMPCTL & SMPBUSY` tells whether it still does. `k_wavstop()` ends it early. Set `SMPVOL` to about 4 for a sound beside music ([kernal.md](kernal.md#recorded-sound--ea73-and-0940), [ADR 0122](adr/0122-play-wav-files.md), [ADR 0126](adr/0126-play-mp3-files.md)).
- Memory-manager helpers that return `0` when done or `0xFF` when refused: `mm_stash(main, bank, off, len)`, `mm_fetch`, `mm_fill(bank, off, len, value)`, `mm_move`, and `mm_copy`. `mm_rect(bank, off, stride, dbank, dst, dstride, width, rows)` copies a rectangle, from main memory when `bank` is 0, and `mm_rectkey(..., rows, key)` leaves out the color `key` so the background shows through ([ADR 0116](adr/0116-block-copy-and-print.md)). They do not clip. To expand 4-bit pixels, set the rectangle registers and `MMPAL` and store `MMRECTP` to `MMCMD`.
- Register names that match `include/kernal.asm`: `BANKSEL`, `RAMRDO`, `PAGE2SW`, `KEYLAT`, `PACKCOL`, `MMCMD`, and the rest.
- `six_sys(entry)` with the `SYS*` addresses and `OS_*` slots, to call any syscall directly (for example `SYSRDIR` to list a directory).

## Limits

- cc65 has no floating point.
- Only the OS shell compiles C. The monitor loads no files, and `six file` takes assembly.
- Compiling takes a moment on every run. To skip it, copy a built image into `/bin`.
