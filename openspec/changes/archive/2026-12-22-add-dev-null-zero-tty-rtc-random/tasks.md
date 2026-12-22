## 1. Devices

- [x] 1.1 In `internal/osfs/dev.go`, add `null`, `zero`, `tty`, `rtc`, `random` to `devNames` and handle them in `openDev`, `readDev` and `writeDev` per the spec's modes.
- [x] 1.2 Add `FS.Random func() byte`; in `internal/monitor`, set it to run kernal `RND` and restore registers, PC and flags like `Screen`.
- [x] 1.3 Accept `> /dev/null` and `< /dev/null` in `devRedirect`.
- [x] 1.4 Unit tests in `internal/osfs`: listing, modes and refusals, zero fill, rtc format, random through a stub hook and `EIO` without one, tty bypassing redirect, null redirects.

## 2. Behavior and docs

- [x] 2.1 Godog scenario in `features/` for `null`, `zero`, `tty`, `rtc` and `random`, with a small test program.
- [x] 2.2 Write the next ADR and add it to `docs/adr/README.md` and the AGENTS.md list.
- [x] 2.3 Update deck slides `os`, `syscalls`, `glance` (ADR count) and `next`, then republish the artifact.
- [x] 2.4 Run `make test`, `make lint` and `make bdd`.
