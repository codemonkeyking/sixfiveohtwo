# Design

## Context

`osfs` serves a virtual `/dev` before the mounted root (`internal/osfs/dev.go`). A device opens into a handle with a `dev` name; `readDev` serves stdin and `writeDev` serves stdout and stderr. `osfs.FS.Screen` already lets the host run a kernal routine for the screen.

## Decisions

- **Same mechanism.** Add the five names to `devNames` and branch on the name in `openDev`, `readDev` and `writeDev`. No new I/O registers.
- **`random` uses `RND`.** Add an `FS.Random func() byte` hook, set by `internal/monitor` to run kernal `RND` and restore registers, PC and flags, like `Screen`. With no hook set, reads fail with `EIO`.
- **`rtc` is text, snapshotted at open.** The time comes from the same host clock as ADR 0075, formatted once at open, so a program reads one consistent line across several reads. Text beats binary here because `cat /dev/rtc` should work.
- **`tty` read returns 0 bytes.** Reading the keyboard from a syscall stays unsupported (ADR 0077); this is recorded rather than faked.
- **Modes.** `null` and `zero` accept read and write; `tty` accepts write only for output (read returns 0); `rtc` and `random` are read-only, so write-open fails with `EACCES`.
- **Redirects.** `> /dev/null` discards program output and `< /dev/null` gives empty input. Other new devices as redirect targets fail with `EACCES`, as for any non-stream device.

## Risks

- Large `random` reads run `RND` per byte on the host, so they cost more than a direct loop. Acceptable; reads are bounded by the program's buffer.
