# Tasks

Each test comes before its code. Only 5 needs a railroad.

## 1. The packets

- [x] 1.1 `crates/dcc`: turnouts worked out by hand, all 2,040 there and back, stop, idle, packets for others, faults, and lines of text. `cargo test -p six-dcc` passes

## 2. The port

- [x] 2.1 `crates/computer/tests/dcc.rs`: events, repeats, counts, commands, refusals, and a program that begins anew; then the registers. `cargo test -p six-computer --test dcc` passes; `is_device` knows the port, and the spec of sound no longer calls the slot free
- [x] 2.2 `-dcc` in `crates/six`, with a program and a session over TCP. `cargo test -p six --test sessions` passes
- [x] 2.3 Names in `include/kernal.asm`, `six.def` and `docs/six-h.md`; `docs/memory-map.md`, `docs/hardware.md` and `docs/kernal.md`; ADR 0201

## 3. tower

- [x] 3.1 `examples/test/tower_test.c`: conditions, actions, errors, order, `after`, 17 that wait, circles, refusals and the stop; then `acts.h` and `rules.h`
- [x] 3.2 `crates/examples/tests/all/tower.rs` with a pretend track: the page, power, a burst, `-s`, space, `g` and `q`; then `examples/bin/tower.c`
- [x] 3.3 `features/tower.feature`; `docs/c.md`, whose rules a test reads; `README.md`; ADR 0202

## 4. Integration

- [x] 4.1 The slides `memmap`, `hwfind`, `examples`, `glance` and `next`, published
- [x] 4.2 `make check` passes
- [x] 4.3 LocoNet: `crates/loconet` with messages worked out by hand; the port with echoes, a lost one, 65 commands and the end; `six -dcc` with a path; `tower` with a pretend LocoNet; the recording of the owner played through a pseudo-terminal

## 5. With the owner at the railroad

- [ ] 5.1 `tower` without `-s` shows the power and turnout 1 as the throttle moves it
- [ ] 5.2 After a yes for that run: `tower -s` moves one turnout, and the space bar stops one engine
