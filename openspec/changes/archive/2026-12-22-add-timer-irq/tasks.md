# Tasks

Write each task's test first and see it fail for the expected reason.

## 1. Processor IRQ

- [x] 1.1 In `internal/cpu`, test IRQ entry (pushed bytes, B clear, I set, 7 cycles), masking by I, `CLI` with the line held, and `RTI`; then add `CPU.IRQ` and the shared interrupt helper in `internal/cpu/opcode`. The new tests and `hwbrk_test.go` pass.
- [x] 1.2 Test that an IRQ landing on a `Pause` address calls `Pause` for it once, that a line never released ends in `limit`, and that BRK still stops; then place the check in `RunFromMemory`. Tests pass.
- [x] 1.3 Test `CPU.Halted` with `RunOptions.Halts` on (stop `halt`, resumes correctly) and off (run goes on); then add both. Tests pass.

## 2. Timer device

- [x] 2.1 In `internal/computer/timer_test.go`, test period (including 0), exact ticks, restart, stop, count capture, flag, acknowledge and unused bytes per the `interval-timer` spec; then add `timer.go` and route it in `mapLoad`, `mapStore` and `IsDevice`. Tests pass.
- [x] 2.2 Test the IRQ line (on, off, acknowledged, stopped, and `CPU.IRQ` nil while off) and halt (to the tick, flag already set, timer stopped); then add them and `ResetTimer`. Tests pass.
- [x] 2.3 Name the registers in `include/kernal.asm` and `include/go65.h`; a test assembles a program that uses the names, and a C program that halts for ticks builds and runs.

## 3. ROM handler

- [x] 3.1 Test that `$FFFE` points into ROM, that a program handler runs once per tick, and that with no handler the program's registers and flags survive; then add the handler and vector to `rom/monext.asm`. Tests pass.
- [x] 3.2 Update the free-ROM pins in `rom/free_test.go` by exactly the bytes used, and any image-range test in `rom/firmware_test.go`. `go test ./rom` passes.

## 4. Sessions

- [x] 4.1 In `internal/monitor`, test that a halt calls `Sync` and paints, takes no key, and stops on Ctrl+C; then handle `halt` in `pump`. Tests pass.
- [x] 4.2 Test that the timer is reset after a program's `RTS`, Ctrl+C, a bad stop, and a monitor GO without a root; then add the reset option and pass it from `cmd/go65`. Tests pass.
- [x] 4.3 Test that COUT output under a fast timer IRQ has no repeated characters, and that `/dev/stderr` writes and `/dev/random` reads do not run the handler; then set I in `screenWrite` and `randomByte`. Tests pass.
- [x] 4.4 In `cmd/go65`, test that `runHosted` paces and flushes on `halt` and respects `-cycles`; then handle it. Tests pass.

## 5. Programs

- [x] 5.1 Write failing Godog scenarios in `features/timer.feature` for `sleep` (cycles spent, typed-ahead `ls`, usage error) and an IRQ tick counter; then add `examples/bin/sleep.asm` and `examples/ticks.asm`. The scenarios pass.

## 6. Records

- [x] 6.1 Write ADR 0113 (IRQ line, timer slot, vector register, halt), noting that it ends ADR 0079's "IRQ and NMI are still not modeled" for IRQ. It appears in `docs/adr/README.md` and the `AGENTS.md` list.
- [x] 6.2 Update `docs/memory-map.md`, `docs/kernal.md` (handler rules), `docs/c.md`, and `docs/hardware.md` (slot built, IRQ pin, `RDY` on halt, vectors in use). Each matches the register table in design.md.
- [x] 6.3 Update deck slides `memmap`, `hwmap`, `hwfind`, `examples`, `os`, `glance` (ADR and line counts) and `next`, and republish the changed files. The live artifact shows them.

## 7. Integration

- [x] 7.1 Run `make test`, `make lint` and `make bdd`; all pass.
