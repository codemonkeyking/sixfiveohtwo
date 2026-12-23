# 127. ls prints columns from names kept in bank 1

Date: 2026-12-23

## Status

Accepted

## Context

`ls` printed one name a line as the directory was read, so it never knew the widest name or the count that columns need. It is a built-in of `/bin/sh` ([ADR 0110](0110-shell-in-bin.md)), whose 3,328 bytes had 45 left.

## Decision

- **On the screen, `ls` of a directory prints equal columns**, in name order down each, two spaces apart, in at most 79 characters. A row of 80 would leave a blank row after its new line. `ls -l`, `ls` of a file, and output to a file or a pipe (bit 7 of `STDSTAT`) stay one entry a line.
- **The names wait in bank 1 at `$7800`–`$B7FF`**, in up to 255 slots of 64 bytes. It is scratch: the next `ls` overwrites it, and a program may use it while it runs. Rejected: main memory, where the last program is; and reading the directory once for each row.
- **A name over 38 characters, with its `/`, or a 256th entry means one name a line.** `ls` opens the directory again and prints it as before. Two columns of 39 do not fit, so no longer name needs a slot.
- **The layout is in ROM, the collecting in the shell.** `SYSCOLS` (`$FC20`) prints the slots in columns, and `SYSSLOT` (`$FCD8`) points the memory manager at one. They sit in the gaps around WAIT.
- **Built-ins end with RTS**, as programs do, and share the jump to the failure message. That freed 49 bytes of the shell.
- Rejected: `ls` as a `/bin` program, which would load over the last program, wait for a native build the first time, and be missing from roots with only a shell.

## Consequences

- 150 bytes of ROM are used; 717 are free. The shell has 7 bytes left, so the next built-in needs room first, for example by moving `num8` (92 bytes) to ROM.
- With `-headless` the screen goes to the host's stdout, so a host pipe gets columns too. `ls | cat` in the shell gives one name a line.
- Names are counted in bytes, so one with letters outside ASCII takes a cell a byte, as it does on the screen.
