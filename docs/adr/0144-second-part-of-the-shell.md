# 144. The shell has a second part that programs overwrite

Date: 2026-12-25

## Status

Accepted

## Context

The resident shell filled its 3,328 bytes at `$BB00`–`$C7FF` ([ADR 0110](0110-shell-in-bin.md)), and the ROM, which already holds some of its texts and routines ([ADR 0128](0128-shell-wildcards.md)), has free gaps of 15 and 12 bytes. New shell features need room, and `mcc` built with cc65 has only 146 bytes left below `$BB00`, so programs cannot pay for it. The measurements are in [the memory review](../review/memory.md).

Most of the shell runs only while no program does. Only what a program returns to or calls has to stay.

## Decision

- `sh.asm` has a second part of up to 2,048 bytes at `$C800`–`$CFFF`, where a C program has its stack. It is the rest of the same image, so it runs where it loads and the two parts call each other with plain JSRs.
- The cold start stashes it to text bank `$1700`–`$1EFF` with one memory-manager command. `tidy`, which runs before every prompt, queued line and pipeline stage, and after a stopped program, fetches it back.
- Whatever runs once a program is loaded, or is called by a program, stays in the first part: the entry table, the prompt and its stages, loading and calling, `mon`, the error printers and the queue syscall. The built-ins `ls`, `rm`, `mv`, `mkdir` and `more` and the wildcards are in the second.
- Rejected: small pages copied into a window of the first part. They need a dispatcher, code assembled for another address, and resident bytes for the window. Also rejected: a lower start of the shell, which takes the memory from every program.

## Consequences

- The shell has 5,376 bytes, of which about 2,000 are free, and no program lost any.
- What a program leaves at `$C800`–`$CFFF` is gone at the next prompt, so `mon` cannot look at it afterwards. After `mon path` it can.
- A program that writes `$1700`–`$1EFF` of the text bank breaks the shell, as one that writes the queue or the stage list does.
- The assembler does not notice when the first part runs into the second. The test `the_shell_of_bin_fits` does.
