# Design

## Context

`exec` loads a program over the caller (ADR 0065), so a `/bin` program cannot run another and continue. `cpp` and `mcc` are separate programs joined by a redirect, and the filesystem reports no times. `mcc` compiles C, so `make` can be a mini-C program like `cpp`.

## Goals / Non-Goals

**Goals:** rebuild only stale targets; make the `cpp` + `mcc` pair one command.

**Non-Goals:** variables, `.PHONY`, `-j`, includes, implicit rules beyond `%` patterns, header dependency scanning.

## Decisions

- **Queue, not exec.** `make` decides which commands are stale and hands them to the shell through `SYSQUEUE` (a path-like string at `PATHPTR` appended to a queue in the OS area). The shell runs them after `make` returns. Alternative: make `make` a shell built-in, which would put parsing in ROM, where space is tight.
- **Time comes from the host.** `SYSSTAT` returns mtime seconds from `os.Root.Stat`, at the next free slot after `SYSRENAME`. Equal times count as up to date.
- **Dependencies are decided before running.** A target built by a queued command has no new mtime when `make` checks the parent, so `make` treats a target as stale if any prerequisite was queued.
- **Exit status in `$AD`.** Programs had none, so `exit(n)` stores its low byte there, the shell sets it to 1 on its own errors, and the host drops the queue when it is nonzero at the next prompt. The change adds the ROM and runtime support for it.
- **Echo before redirect.** The host hands the line over unparsed with a flag, so the shell echoes it before the `>` file opens.

## Risks / Trade-offs

- A command that edits a prerequisite is not seen until the next `make`.
- Whole-second times can hide an edit made right after a build; accepted.
- Queue limits (16 lines of 80 bytes) cap how many rules one run can chain.
