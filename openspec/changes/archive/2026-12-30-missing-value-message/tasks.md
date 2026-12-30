# Tasks

## 1. The host assembler

- [x] 1.1 Cases in `errors()` of `crates/assemble/tests/assemble.rs`: each of the eight branches that grow alone, `BNE`, `LDA #` and `.byte 1,` give `missing value`; `LDA <` stays `undefined label: <` and `JMP` stays `unknown mnemonic: JMP`. `cargo test -p six-assemble` shows them fail with `undefined label: `
- [x] 1.2 `value()` in `crates/assemble/src/encode.rs` says `missing value` for an empty text; the tests of 1.1 pass

## 2. asm

- [x] 2.1 Fixed lines ahead of the random ones in `odd_lines_are_refused_as_on_the_host` (`crates/examples/tests/all/random.rs`): the lines of 1.1, and `jne ; x`, `.byte ,`, `JNE <`, `JNE A`, `JNE #` and `LDA ,X`. The count of refused lines is still that of the random ones. `cargo test --release -p six-examples --test all random::odd_lines` shows the test fail with the usual seed
- [x] 2.2 In `examples/src/asm/enc.c`, `mustvalue()` says `missing value` for an empty text, and `doinst()` loses `(grows && mode == M_IMP)`; then `make tools`. The test passes with the usual seed and with `RANDOM_SEED=23` and `33`, and `git status` shows `examples/bin/asm` as the only image that changed

## 3. Integration

- [x] 3.1 `make check` passes
