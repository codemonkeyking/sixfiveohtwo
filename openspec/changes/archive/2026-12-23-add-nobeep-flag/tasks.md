# Tasks

Write each test first and see it fail for the expected reason. Run the full gates in group 2 only.

## 1. The flag

- [x] 1.1 In `cmd/go65`, test that `parseArgs` sets `noBeep` for `-nobeep`, leaves it false without, and that `-h` lists the flag. Then add the flag, the `launch` field and the usage line. The tests pass.
- [x] 1.2 In `cmd/go65/audio_test.go`, test recordings with `noBeep`: the monitor, the shell and a window shell session hold no loud samples; a shell that runs a program with a 0.1 s tone holds that tone only; a file run is the same with and without the flag. Then skip `powerOn` at both calls in `startLaunch`. The tests pass, and `TestPowerOnBeep` passes unchanged.
- [x] 1.3 Describe `-nobeep` in `README.md` beside `-wav`. `echo X | go run ./cmd/go65 -headless -nobeep -wav out.wav`, with `out.wav` in a temporary directory, records no tone, and does without the flag.

## 2. Integration

- [x] 2.1 Run `make test`, `make lint` and `make bdd`. All pass.
