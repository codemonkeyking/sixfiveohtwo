## Decisions

- **A built-in, not a `/bin` program**, like `more` and `rm`: add `"clear"` to the name table and `b_clear` to `btab` (`rom/shell.asm` near line 1000), and extend the header comment.
- **Redirect check.** CLS acts on the screen even when output is redirected (standard-io spec), so `b_clear` first reads the port status at `$D0A0` and returns to the prompt unchanged when bit 7 is set. This also covers a pipe stage.
- **Row 0.** `b_clear` calls `KCLS` (the cold-entry path does the same at `shell:`) and jumps to `prompt`. The prompt "starts on a new row" rule must not leave row 0 blank; task 1.2 checks what the cursor does after CLS and fixes the order if a blank row shows.
- **Arguments.** Extra words are ignored. No flags.
- **Colors.** `b_clear` restores palette slots 0 and 15 with SETPAL from two 4-byte tables in the shell (the defaults in `internal/text`), then CLS, then marks the next prompt white on black. The mark is `CLRNOW=$F0` with `CLRCHK=$0F` in zero page `$4D`/`$4E`; `tidy` reads and zeroes it, so only the prompt right after `clear` is white and later ones return to `SHCOL`. Two bytes must match so a program's leftover zero page cannot turn a prompt white.
- **Hires palette.** The hires pages index the same 256-slot palette at `$1300` in the text bank, so `clear` also loops SETPAL over slots 16-255 with `i i i FF` built in IOBUF, matching `text.InitPalette`. Slots 1-14 are not touched.
