## 1. Device

- [x] 1.1 Add `internal/computer/rtc.go`: constants, snapshot state, `Now` source on `Computer`, load/store handlers
- [x] 1.2 Hook the handlers into `mapLoad`/`mapStore` in `internal/computer/bank.go` and update `IsDevice` if it lists store registers
- [x] 1.3 Add `rtc_test.go`: known time, rollover consistency, zero before snapshot, read-only fields, year above 255

## 2. Firmware and example

- [x] 2.1 Add the `RTC*` names and a comment block to `include/kernal.asm`
- [x] 2.2 Add `examples/clock.asm` (documented, per ADR 0049) that snapshots and prints the date and time, and a Godog scenario using a fixed time

## 3. Records and docs

- [x] 3.1 Write ADR 0075, add it to `docs/adr/README.md` and the AGENTS.md list
- [x] 3.2 Update deck slides `memmap` and `glance` (ADR count), `next`, and `examples`
- [x] 3.3 Remove item 7 from `docs/backlog.md`

## 4. Integration

- [x] 4.1 Run `make test`, `make lint`, and `make bdd`
