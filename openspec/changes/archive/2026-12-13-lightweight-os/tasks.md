# Tasks

## 1. Decision and layout

- [x] 1.1 Write ADR 0065 (OS ROM at `$DA00`, editor moved to `/bin/vi`, request codes 13–22, ZP `$A0`–`$AF`, OS RAM `$1800`–`$19FF`, `/bin` formats). Update `docs/adr/README.md`, the AGENTS.md list, ADR 0059's status note, and `docs/memory-map.md`.
- [x] 1.2 Add `include/os.asm`: syscall entry names, ZP argument names, `IOBUF = $1800`, `CWDBUF = $1900`, `ARGPTR`, error codes. Include only, no bytes.

## 2. Host file system (`internal/osfs`)

- [x] 2.1 `osfs.Open(dir)` returns an `FS` over `os.Root` with cwd `/`. Path resolution: absolute or cwd-relative, `path.Clean`, `..` at `/` stays. Unit tests: escape by `..`, symlink escape refused, cwd stays inside.
- [x] 2.2 Handle table (4 slots): open read/write/append (open reports the file size), read 256-byte blocks, write, close, close-all. Readdir with name order, directory flag, and 3-byte size. Linux-style error codes. Unit tests for counts 256/44/0, EMFILE, EBADF, ENOTDIR.
- [x] 2.3 Chdir, getcwd, mkdir (EEXIST, ENOENT, ENOTDIR). Unit tests.
- [x] 2.4 Exec lookup: `bin/<name>` binary with load header, else `bin/<name>.asm` assembled at its origin. Firmware-range refusal through `computer.FirstFirmware`/`FirstFirmwareChange`. ENOENT when neither exists. Unit tests.

## 3. Requests and boot

- [x] 3.1 `monitor.WithFS(fs)` and request codes 13–22 in `Host.pump` (22 SCREEN reuses the full-screen enter/leave logic): read arguments from ZP `$A0`–`$AF`, move data through `$1800`/`$1900`, write status/count/size.
- [x] 3.2 A start-PC option, so `Start`/`StartWindow` can boot the shell instead of the monitor.
- [x] 3.3 `/bin/*.asm` assembles from its host path so `.include` resolves host-relative (design decision 9). Test that `examples/bin/vi.asm` assembles through EXEC.

## 4. Remove the resident editor

- [x] 4.1 Remove `rom/editor.asm` from `rom/firmware.go` and `computer.New`. Remove the monitor's `E` dispatch so `E` is an address again. Remove host requests 7/8 and their Go code (`serviceOpen`/`serviceWrite`). Keep the full-screen enter/leave logic for SCREEN. Update the firmware overlap test.
- [x] 4.2 Move the editor source to `examples/bin/vi.asm` (`* = $A000`, kernal/os includes, ADR 0049 style). Path from `ARGPTR` into `$1700`, open and `:w` through the syscalls in 256-byte blocks via aux RAMWRT, refuse files over 32768 bytes from the open size, `screen` syscall, and RTS on quit.

## 5. Shell ROM (`rom/shell.asm`)

- [x] 5.1 Image at `$DA00` below `$F000`: syscall jump table and stubs (store code at `$93`, JSR YIELD, carry from status). Embed it in `rom/firmware.go`, load it in `computer.New`, and extend the overlap test.
- [x] 5.2 Cold entry, prompt from `getcwd`, line reader with cursor and Backspace, word splitter, and dispatch.
- [x] 5.3 Built-ins `cd`, `mkdir`, `ls` / `ls -l`, `cat`, and `mon`, with the Linux-style error messages.
- [x] 5.4 `cat > file` (typed lines until Ctrl+D) and `cat src... > file`.
- [x] 5.5 `/bin` dispatch: EXEC, set `ARGPTR`, JSR through a trampoline, return to the prompt. `command not found` and the loader's errors.

## 6. go65

- [x] 6.1 `-root dir` flag: validate the directory, open `osfs`, boot the shell in the window or terminal. Error for `-root` with `.asm` files. Tests with the fake window.

## 7. Samples, tests, docs

- [x] 7.1 `examples/bin/echo.asm` (prints its arguments) and a `make os` target that runs `go65 -root examples`.
- [x] 7.2 Monitor-package tests driving the shell: prompt, every built-in scenario, redirection, `/bin` binary and `.asm`, arguments, `command not found`, firmware refusal, `mon`, and `screen` in a terminal. Port `internal/monitor/editor_test.go` to open files with `vi` from the shell, and update the firmware-store test to use the shell and `vi`.
- [x] 7.3 BDD feature `features/os-shell.feature` covering the main shell scenarios. Port `features/asm-editor.feature` steps (`I edit`) to boot a root and run `vi`. Drop the hex-monitor `E` scenarios.
- [x] 7.4 `docs/os.md` (built-ins, syscalls, `/bin` formats, `vi`) and README: an OS section, remove `E` from the monitor table, and update the map line and the `rom/` file table.

## 8. Integration

- [x] 8.1 Run `make test` (add `internal/osfs` to the coverage list), `go test ./...`, `make lint`, and `make bdd`.
