# Tasks

## 1. Window

- [x] 1.1 Add `(*Screen).SetTitle(name string)` in `internal/display/window`: `sixfiveohtwo - <name>`, or `sixfiveohtwo` when empty, set through `fyne.DoAndWait` after `ready`. Factor the title text into a testable helper and unit-test it.

## 2. Monitor

- [x] 2.1 Add `monitor.WithTitle(func(string))`. After `assembleFile` succeeds in `serviceAssemble` and `serviceRun`, call it with the base name without extension. Do not call it on failure.
- [x] 2.2 Tests in `internal/monitor`: `RUN .../hello.asm` reports `hello`, `A .../ttt.asm` reports `ttt`, and a failing `A` reports nothing.

## 3. go65

- [x] 3.1 Add a `titler` interface check on the opened window. Pass `WithTitle(w.SetTitle)` into the window monitor session, and call `SetTitle` with the first launch file's name after it loads.
- [x] 3.2 Tests in `cmd/go65` with the fake window: the monitor session's `RUN` and a launch file both set the title.

## 4. Integration

- [x] 4.1 Run `make test`, `go test ./...`, `make lint`, and `make bdd`.
