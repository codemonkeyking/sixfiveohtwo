# Design

## Context

Programs return to `/bin/sh` with RTS, so what they return to has to be resident. Everything else in the shell runs only while no program does. The boot loads `/bin/sh` with the shell region open (ADR 0110), and `$C800`–`$CFFF`, the C stack, may be written by any image.

## Goals / Non-Goals

**Goals:** 2 KB for shell code, no ROM bytes, no memory taken from programs, no change to a command.

**Non-Goals:** several pages that replace each other, new shell features, a change of the ROM or the memory map of programs.

## Decisions

- **The second part runs where it loads, at `$C800`–`$CFFF`.** The image of `sh.asm` just goes on past `$C7FF`, so there is no relocation, and calls between the parts are plain JSRs. Rejected: small pages copied to a window in the resident part, which need a dispatcher, an assembler that can place code for another address, and resident bytes for the window.
- **One copy each way.** The cold start stashes the 2,048 bytes to text bank `$1700` with one memory-manager command. `tidy`, which runs before every prompt, queued line and pipeline stage, and after a stopped program, fetches them. The copy takes no cycles.
- **What must stay resident:** the entry table, prompt and stages, loading and calling a program, and everything reached after a load: `mon`, the error printers, the queue syscall. `cat` and the line editor stay for now.
- **`$1F00`–`$1FFF` and `$0000`–`$03FF` of the bank stay free** for data of the shell, such as a history.

## Risks / Trade-offs

- [A program writes over `$1700` in the text bank] → The same holds for the queue and the stage list. No example does; a test runs the ones that keep pictures there.
- [What a program left at `$C800`–`$CFFF` cannot be looked at with `mon`] → Documented. The rest of memory is as before, and `mon path` still shows a loaded file there.
