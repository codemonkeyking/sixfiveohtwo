# Design

## Context

See proposal.md for the motivation. In `examples/bin/sh.asm`, `vexp` replaces variables once per line, before wildcards and operators. `prompt` runs after every command and stage and calls `qexit`, which empties the queue when `EXITST` is not 0 and clears it. 442 bytes are free in the part of the shell that stays while a program runs, and 788 in the other, which is fetched before every line.

## Goals / Non-Goals

**Goals:** a kept status that `&&` can use later; arguments with no limit but the line's.

**Non-Goals:** a difference between `$*` and `$@`. Without quotes `sh` has none either; backlog 8 decides it.

## Decisions

**The kept status is a byte in the first part of the shell**, `STATUS`. That part is never fetched again, so the byte lasts, and no zero page is safe from programs. `qexit` copies `EXITST` there only when it is not 0. `STATUS` is set to 0 where a program or built-in starts and where an assignment succeeds, after `vexp` has read it. So an empty line changes nothing without a check for it. `exit` in a script skips that 0. Rejected: copying at every prompt, which would make an empty line a success.

**A pipeline needs nothing more.** Each stage sets the status, so the last one stays. A stage that cannot start ends the pipeline here, so `nosuch | cat` gives 127, where `sh` runs `cat` and gives 0.

**The host sets the status of a stopped program.** `stop_program` stores 130 or 132 in `EXITST` beside the text in `IOBUF`, and `abort` calls `qexit`, which also drops the queue. Rejected: the shell reading the reason out of the text.

**127 and 126 are set at `d_err`**, by whether the error is `ENOENT`. Errors that print and set no status today (`opmsg`, `mon path`, `sn_err`, `line too long`) set 1. The last two reach the prompt without `qexit`, so they set `STATUS` too.

**Words wait in five pages of bank 1, `$EB00`–`$EFFF`.** `$EB00` holds the word for `$_`. `$EC00` to `$EF00` hold, for each of the four scripts, the words from the script's name on, with one space between. A page holds more than a line can, so there is no new error, and the page is `$EB` plus the depth. `xmas` keeps pictures up to `$EAFF`, and nothing else in `examples/` goes there. Rejected: the script's record, whose 128 bytes hold its path; and `$F503`–`$F5FF`, which would limit arguments to 63 bytes for each script.

**One routine finds word n** of a page fetched into `ARGBUF`, which is free until `tokenize`. `$0` is word 0, `$*` everything from word 1, and `$#` the count. With no script running the page is replaced by the text `sh`, so the prompt needs no other case. The page is fetched for each parameter, which costs little and needs no second buffer. `$?` and `$#` share a small routine for decimal numbers; `SYSNUM8` prints eight columns to the screen.

**`$_` is stored when a command starts**, from the split words, so after expansion and without redirects, as in `bash`. A flag set where a line comes from the queue skips it: a program that is built first would otherwise leave `$_` at the words of `run`, and in `sh` the commands of `make` do not change it either. There is one `$_`, not one for each script. After `sh go a` it is the last word the script used, where `sh` would give `a`.

**The new code is in the second part**, except `STATUS`, the flag and the changes to `qexit`, `abort` and `d_err`. `vexp` and the start of a command both run before a program can overwrite it.

## Risks / Trade-offs

- [`$1` or `$?` meant as text is now replaced, and there are no quotes to stop it] → documented as breaking; `$` alone, `$$` and `$.` stay.
- [A line that builds its program is expanded again when `run` queues it (ADR 0145), so a value such as `$1` would be replaced then] → known since ADR 0145; the new names make it a little more likely. Backlog 8 has to settle it with quotes.
- [A program that writes `$EB00`–`$EFFF` of bank 1 changes arguments] → recorded in the memory map, as for history and variables.
- [The host sets a status that a real machine would have to set in its own interrupt handler] → the same holds for the text it writes today; note it in `docs/hardware.md`.
- [Room] → estimated at 300 to 400 bytes, mostly in the second part; `the_shell_of_bin_fits` checks it.
