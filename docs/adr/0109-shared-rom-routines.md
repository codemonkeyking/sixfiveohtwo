# 109. Shared ROM routines live in the monitor at fixed addresses

Date: 2026-12-21

## Status

Accepted

## Context

The four ROM images each carried their own copy of small routines: hex digit output four times (monitor, monitor extension, shell, loader), hex digit parsing and upper-casing twice (monitor, extension), and the missing-operand message twice in the shell. The extension window (`$D000`–`$D8FF`) and the shell window (`$D900`–`$E7FF`) were nearly full, while the monitor had 328 free bytes. The monitor and extension must run with no shell ([ADR 0082](0082-minimal-monitor-without-file-commands.md)), and the kernal's jump table is a published interface for programs.

## Decision

- The monitor image holds the shared routines at a fixed origin, `$F7C0`, as a table of `JMP` entries: `HEXHI` `$F7C0` (A = a byte, returns the ASCII of its high nibble), `HEXLO` `$F7C3` (low nibble), `HEXVAL` `$F7C6` (a character to its hex value, carry set when it is not one), `TOUPPER` `$F7C9`. They keep X and Y.
- The extension and the shell name the addresses in their own source; `rom/shared_test.go` pins each address, that it is a `JMP` into the monitor, and that the sources agree. The monitor never calls into the shell.
- The monitor's `print_hex`, the extension's `mhex`, `hexv` and `upper`, the shell's `hexout`, and the loader's hex output call the shared entries. The shell's `mkdir` and `rm` share one missing-operand message.
- Measured and rejected, because each frees fewer bytes than its helper costs: inline strings for `puts` (only three single-use strings), a shared kernal memory-manager command setup (the nine sites differ), and merging `skipsp` (the monitor and extension keep their cursor in different variables).
- `rom/free_test.go` records the free ROM per window and fails if it shrinks.

## Consequences

Free ROM rises from 1,053 to 1,106 bytes: the extension window from 99 to 144, the shell window from 140 to 158, the loader window from 76 to 84. The shared entries use 9 bytes at `$F7C0`–`$F7C8`, plus the 13-byte body, out of the monitor's free block. A change that moves the monitor's code must keep `$F7C0` fixed.
