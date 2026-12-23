# Proposal

## Why

The shell cannot name a group of files: `rm`, `cat` or `ls` of all `.asm` files means typing each name. It also keeps only 8 words of a line and drops the rest without a message, which a wildcard would run into at once: `examples/bin` has 21 names.

## What Changes

- A word with `*` or `?` in its last path part, such as `*`, `*.asm` or `src/?.c`, is replaced by the names that match, in name order, before the line runs. Built-ins, programs, pipelines and queued lines all get them.
- A pattern that matches nothing stays as typed, as in Unix, and the command reports it.
- A line may hold as many words as fit its 254 characters, not 8. An expansion that does not fit prints `too many arguments` and runs nothing.
- `main` in C programs gets every word, not the first 8, with cc65 and with mini-C.
- `ls` takes several paths: files first, in columns, then each directory under its name. Today it lists only the last one.
- Reading the file that `>` is writing is refused. Today `cat b a > a` grows without end once `b` is over 4 KB, and `cat * > all` would do so every second time.
- A command line that is too long for the build queue says so. Today it does nothing, silently.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `os-shell`: wildcards, the word limit, several paths for `ls`, and the refusal to read the output file.
- `c-runtime`: `argv` holds every word of the line.
- `mini-c`: `argv` holds every word of the line.

## Impact

- `examples/bin/sh.asm`, which has 7 bytes left, and `rom/shell.asm` or the gaps of the other ROM images, which take over texts and leaf routines, 615 of the 717 free bytes.
- `lib/go65/args.c`, `examples/lib/mcc/crt.asm`: the `argv` table moves to `$0700`.
- `internal/osfs`: opening the output file for reading fails.
- Memory map: the uses of `$0300` and `$0700`. No new hardware.
- ADR 0128, `docs/os.md`, `docs/c.md`, `docs/mini-c.md`, `docs/memory-map.md`, `docs/hardware.md`, `README.md` and the status deck. No new dependency.
