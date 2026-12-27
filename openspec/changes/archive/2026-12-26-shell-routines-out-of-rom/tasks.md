# Tasks

## 1. Error texts

- [x] 1.1 In `crates/monitor/tests/tools.rs`, add a test program that fills `$C800`–`$CFFF`, calls `SHERRT` and prints the text, for codes 2 and 99; verify that it fails because the entry is missing
- [x] 1.2 Add `SHERRT` `$BB0F` to the table of `sh.asm` with the eight error texts, `EMMISS` and `EMMANY` in the resident part, and name it in `include/os.asm`; verify that 1.1 passes
- [x] 1.3 Add a test that raises each of the shell's ten own messages after a program has filled `$C800`–`$CFFF`; verify that it passes with the texts still in ROM
- [x] 1.4 Move those ten texts to the second part, load them by address, split `plerr`, and use `SHERRT` for codes in `sh.asm`; verify that 1.3 and `crates/monitor/tests/shell.rs` pass
- [x] 1.5 Change `tool.asm` and `vi.asm` to `SHERRT`; verify with `crates/monitor/tests/tools.rs` and `vi.rs`

## 2. Columns, sizes and wildcards

- [x] 2.1 Add a test program that fills `$C800`–`$CFFF`, puts three names in slots and calls `SHCOLS`; verify that it fails because the entry is missing
- [x] 2.2 Move the columns routine to the resident part of `sh.asm` as `SHCOLS` `$BB12`, name it in `include/os.asm`, and use it in `ls.asm` and for completion; verify that 2.1 and the tests of `ls` and Tab pass
- [x] 2.3 Move the number printer to `examples/lib/bin/num8.asm` and include it in `ls.asm` and `wc.asm`; verify that the tests of `ls -l` and `wc` pass and that `crates/bundle` builds both images
- [x] 2.4 Move the matcher into the second part of `sh.asm` beside `gl_match`; verify that the wildcard tests pass

## 3. Out of the ROM

- [x] 3.1 In `crates/rom/tests/rom.rs`, add a test that no image writes `$D870`, `$EA1C`, `$EF33` or `$FC20` and that the ROM does not contain `misplaced wildcard`; verify that it fails
- [x] 3.2 Remove the routines, texts and codes from `rom/shell.asm` and `columns` from `rom/kernal.asm`, and the four names and the shell's own codes from `include/os.asm`; verify that 3.1 passes and that `grep -rE 'SYSERRT|SYSCOLS|SYSNUM8|SYSMATCH' rom include examples` finds nothing
- [x] 3.3 Adapt the tests of `rom.rs` that name the old places (the shell's ranges, `the_loader_ends_below_the_texts`, `wait_and_its_neighbors_have_gaps`) and raise the minimums of `free_rom_does_not_shrink` to what is measured; verify with `cargo test` for that crate

## 4. Documentation

- [x] 4.1 Write ADR 0153 with the measured sizes, what replaces each entry, and that it changes ADR 0127, 0128, 0148 and 0151; add it to `docs/adr/README.md` and `AGENTS.md`, and verify that both links open
- [x] 4.2 Update `docs/os.md` (entry table), `docs/memory-map.md`, `docs/hardware.md` (the ROM rows) and `docs/review/memory.md` (free bytes, suggestion 3); verify that `grep -rE 'SYSERRT|SYSCOLS|SYSNUM8|SYSMATCH' docs` finds only ADRs, the review and the replacement note
- [x] 4.3 Correct the free bytes that `docs/backlog.md` gives for the ROM and the shell; verify against the output of `the_shell_of_bin_fits` and the free-ROM test
- [x] 4.4 Update the slides `syscalls`, `memmap`, `hwmap`, `glance` and `next` where they name the moved parts, the ADR count or what comes next, and republish the changed files; verify that the artifact shows them

## 5. Integration

- [x] 5.1 Run `make check` and verify that all gates pass
- [x] 5.2 Pipe a session with `ls`, `ls -l`, `wc`, `rm nope` and `echo *` to `six -headless -root examples` before and after the change; verify that the output is the same
