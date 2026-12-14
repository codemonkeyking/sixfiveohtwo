# 68. A standard-I/O port, shell redirection, and pipes through temp files

Date: 2026-12-13

## Status

Accepted

## Context

The OS shell (ADR 0065) had `cat > file` as a special case and no general way to send a command's output to a file, feed it a file as input, or chain commands. Programs print through CHROUT and COUT and read keys through RDKEY, so redirection that changed only the shell would miss every `/bin` program. The machine runs one program at a time in one 64KiB address space, so Unix pipes, where both ends run at once, are not possible. A program in an early stage of a pipeline can also overwrite any RAM, including the shell's line buffer and zero page, so a pipeline kept there would not survive its first stage.

## Decision

- A standard-I/O port sits in the I/O page, served by the host like the memory manager (ADR 0067). `$D0A0` reads status: bit 7 when output goes to a file, bit 6 when input comes from one, both clear while the hold bit (bit 0, set by a store) is on. A store to `$D0A1` appends a byte to the output file, CR written as LF. A load from `$D0A2` returns the next input byte, LF read as CR, and `$04` at the end. The port reads `$00` when no root is mounted.
- CHROUT, COUT and RDKEY start with `BIT $D0A0`. The host waits for a key at `$FD11`, after RDKEY's check, instead of `$FD0C`.
- Redirect and pipe files do not use the four program handles. Pipe files are created with `os.CreateTemp` outside the mounted root, and each is deleted once the next stage has read it, or at close-all.
- The host parses each typed line (request 27): it splits stages at `|`, takes `<` and `>` with their paths, rejects a bad line before anything runs, opens the first stage's files, and writes that stage's command back into `LINE`. Request 28, sent at every return to the prompt, ends the stage and sets up the next one. A stage that cannot start, or Ctrl+C, ends the pipeline. Stages run one after another, as MS-DOS ran them.
- `SYSREMOVE` at `$DA2A` (request 26) removes one file and refuses a directory. The shell adds the `rm` and `more` built-ins; `cat` with no file copies standard input.

## Consequences

- Any program that prints through the kernal and reads keys through RDKEY can be redirected without changes. Programs that poll the key latch at `$27` directly, or write to screen memory, are not redirected; full-screen programs such as `vi` should not be.
- A shell built-in's error messages go to the output file, as there is no separate error stream. A stage that cannot start prints its error on the screen.
- `cat | more` shows nothing until `cat` ends, because stages do not overlap.
- `>>` (append) and redirecting to a device are not supported.
