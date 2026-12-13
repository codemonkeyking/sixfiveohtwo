# Tasks

## 1. Host

- [x] 1.1 In `osfs.Exec`, take a word containing `/` as a path: resolve it, ENOENT with `No such file or directory` and EISDIR with `Is a directory` as the message, `.asm` assembled with `.include` from the file's host directory, anything else loaded as a binary, and the firmware refusal for both. Bare names keep the `/bin` lookup and an empty message on ENOENT.
- [x] 1.2 Name the window title from a path's file name without its extension.
- [x] 1.3 Unit tests in `internal/osfs`: relative and absolute `.asm` and binary paths, `.include` from the file's directory, missing path, directory, firmware refusal, and a bare name that does not fall back to the current directory.

## 2. Shell

- [x] 2.1 In `rom/shell.asm`, on ENOENT from EXEC print `command not found` only when `IOBUF` is empty, and otherwise `<word>: <IOBUF>`.
- [x] 2.2 Shell tests in `internal/monitor` for every scenario in the `os-shell` delta, including arguments and the title.

## 3. Features and docs

- [x] 3.1 Scenarios in `features/os-shell.feature` for running a file by relative path and for a missing path.
- [x] 3.2 `docs/os.md` and README: running a file by path, the extension rule, and BRK frames.

## 4. BRK frames and stops

- [x] 4.1 Shell entry `$DA21` (`SHABORT`): reset the stack, settle the screen, print `IOBUF`, prompt. The prompt clears `KEYLAT`.
- [x] 4.2 Pump: while a program runs, paint, sync, and latch a key at BRK; Ctrl+C or another stop resumes at `$DA21` with the reason.
- [x] 4.3 Tests: a framed program until a key, Ctrl+C, an unknown opcode, `./life.asm` from `examples/`, and frames in the go65 window.

## 5. Monitor exit and make targets

- [x] 5.1 The shell's `exit` sends request 23; request 4 (monitor `X`/`Q`) resumes the shell at `$DA24` while a root is mounted. Test `X` and `Q` from `mon`.
- [x] 5.2 Remove the `make mon` target; README, AGENTS.md, and docs point to `make run` and `mon`.

## 6. mon loads a file

- [x] 6.1 `SYSLOAD` at `$DA27` (request 24, `osfs.Load`): load a path, never `/bin`, `.asm` or binary, with messages for every error and the window title.
- [x] 6.2 `mon path` in the shell: load, print `$XXXX`, enter the monitor; on error print `mon: path: reason` and stay. Tests in `internal/osfs` and `internal/monitor`; docs.

## 7. Load images in the monitor

- [x] 7.1 `S` writes the 2-byte load address before the range. ROM `L` passes `[addr] path` to the host; the host loads at the image's address or the override, prints `$XXXX`, and refuses files under three bytes.
- [x] 7.2 Monitor tests and `hex-monitor.feature` scenarios for the header, `L path`, `L addr path`, and a raw file. ADR 0066, ADR 0010 note, README.

## 8. Integration

- [x] 8.1 Run `make test`, `go test ./...`, `make lint`, `make bdd`, and `openspec validate run-by-path`.
