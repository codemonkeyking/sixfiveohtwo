# Design

## Context

See proposal.md for the motivation. Sizes below are counted from the source of `sh.asm`: the first part has 3,105 of 3,328 bytes in use, the second 1,966 of 2,048.

| Built-in | Can it be a program? | Bytes that go |
| --- | --- | --- |
| `ls` | Yes. It uses syscalls and `SYSCOLS` only | about 390 |
| `more` | Yes | about 240 |
| `cat` | Yes, but typed lines need the shell's line editor | about 140 |
| `mv`, `rm`, `mkdir` | Yes, one syscall each | about 95 |
| `clear` | Yes, `SYSCLEAR` leaves its wish for the next prompt in zero page | 9 |
| `cd` | It could, as the host keeps the directory, but it is 31 bytes, and without it a broken `/bin` cannot be looked at | stays |
| `exit` | No: in a script it ends the script, whose record is the shell's | stays |
| `sh` | No: it makes that record | stays |
| `mon` | No: `mon path` loads a file at `$0A00`, over any program | stays |

With their names and table entries (44 bytes) that is about 900 bytes: 700 in the second part, 200 in the first.

## Goals / Non-Goals

**Goals:** room in both parts of the shell, with the same output and errors as today, in both build modes.

**Non-Goals:** removing `SYSCOLS`, `SYSERRT`, `SYSNUM8` or `SYSMATCH` from the ROM (backlog 5); completion and wildcards still use two of them. Fixing pipes for sources that `run` builds.

## Decisions

**Assembly, not C.** A C program would need cc65 or a build of minutes at the machine's speed, and is several KB. In assembly each is a few hundred bytes, which the host assembles in no noticeable time.

**The host assembles them in native mode.** `native_source` in `crates/osfs/src/program.rs` already leaves out `splash`; its list gets the eleven programs. Without that, `ls | more` would queue `run /bin/ls.asm` and lose the pipe (ADR 0100), and each `ls` would show the queued lines. Rejected: letting every `/bin/*.asm` be built by the host, as native mode is there to use the machine's own tools; and committed images, which hide edits to the source.

**Shared code is an include that has code**, `examples/lib/bin/tool.asm`: the next word of `ARGPTR`, open for reading, the next input byte from a file or standard input, and the error lines `name: path: message` with the exit status. ADR 0049 has includes with names only, but `lib/mcc/crt.asm` is one with code already. Each program defines its name and includes it at its end. Files in `lib/` are not programs for `crates/bundle`.

**Programs read `ARGPTR`, not the shell's word table.** `LINE`, `WORDS` and `WORDN` are the shell's own. Wildcards are expanded by then.

**`cat` calls the shell's line editor** through a fifth `JMP` in the entry table at `$BB0C`, named in `include/os.asm`. `getline` is in the first part, which stays while programs run, and touches the second only at the prompt. Rejected: a second line editor in `cat`, which would lose the arrow keys or repeat about 200 bytes; and leaving `cat` built in, which keeps 150 bytes in the part with the least room.

**`cp` writes `.cp~` beside the destination and renames it.** Opening the destination would empty it, which destroys the file for `cp a a`, and paths alone do not show that two names are one file. With the rename that case is harmless, and a copy that fails leaves the old file. `cp` uses `SYSREAD` and `SYSWRITE`, so no byte changes. A joined path over 255 bytes is an `I/O error`, as in `sh`. A typed line is too short to make one, so no test reaches it.

**`grep` finds a fixed text.** Without quotes a pattern could hold no space and `*` would be expanded by the shell. `SYSMATCH` compares whole names of up to 255 bytes, so it does not help. A line is held in a buffer of 4,096 bytes; what is longer is searched in pieces of that size.

**`wc` prints with `SYSNUM8`**, which takes 24 bits, as file sizes have.

**The shell keeps what completion and wildcards share with `ls`:** `openr`, `ls_close`, `ls_read`, `ls_empty`, `ls_put`, `ls_cols`. `ls` gets its own copies.

**Tests install the programs.** `Root::with_shell` and `root_with` write the moved commands and the include beside `sh.asm`. Tests that list `bin` name what they expect again.

## Risks / Trade-offs

- [A root of the user's without the programs loses `ls`] → `docs/os.md` says which files a root needs. The app installs them.
- [In the app they are images, so an edit to `ls.asm` shows only after `asm -o /bin/ls /bin/ls.asm`] → the same as `sh`; add them to that list in `docs/os.md`.
- [`mon` after `ls` no longer shows the last program's memory] → documented; `mon` right after the program works.
- [In a window the host paces programs, but not built-ins, so `cat` of 1,000 lines takes 2 seconds] → Accepted: it is the machine's speed, and Ctrl+C now stops it.
- [Loading a program for each command takes time] → measure `ls` in cycles before and after, and record it in the ADR.
- [Ctrl+C in `cp` leaves `.cp~`] → the next `cp` in that directory replaces it.
- [The 139 command lines in `crates/monitor/tests/shell.rs` guard this change] → they stay as they are, except where they list `bin`.

## Migration Plan

One change after `macos-installer` is merged. Going back is a revert; no file format or saved state changes.
