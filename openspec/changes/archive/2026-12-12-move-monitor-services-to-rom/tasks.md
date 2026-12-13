# Tasks

## 1. Record the decision

- [x] 1.1 Write `docs/adr/0063-monitor-extension-rom.md`: `$D000`–`$D7FF` firmware, request byte `$93`, D/line-assemble/CLS in ROM, the monitor selects text mode after GO/RUN. Add it to `docs/adr/README.md` and the AGENTS.md record list.

## 2. Request byte off VIDMOD

- [x] 2.1 Add a `computer.ReqByte = 0x93` constant and use it in `HostPause`, `internal/monitor` (`pump`, `captureGo`, `applyGoStop`, `serviceRun`, editor services), and tests that poke `$28` as a request.
- [x] 2.2 In `rom/monitor.asm` and `rom/editor.asm` (`EDREQ`), store requests at `$93`. Update the header comments.
- [x] 2.3 Stop writing `$28` in `applyGoStop`. Call `KTEXT` before `print_state` on the GO and RUN return paths. Add tests: GO reads `VIDMOD` unchanged, and a RUN that calls `KGRAPH` returns in text mode.

## 3. Monitor extension image

- [x] 3.1 Create `rom/monext.asm` (`* = $D000`) with a jump table for `DISLINE`, `ASMLINE`, `CLSCMD`. Add `rom.MonExt()` in `rom/firmware.go` and load it in `computer.New` after the editor.
- [x] 3.2 Extend `TestFirmwareImagesDoNotOverlap` so monext stays within `$D000`–`$D7FF` and overlaps no other image.
- [x] 3.3 Add the opcode→mnemonic-index table, the opcode→mode table, and the mnemonic text. Add a Go test that builds the expected tables from the processor's opcode rows and compares them with the assembled ROM bytes.
- [x] 3.4 Make `assembleFile` refuse writes in `$D000`–`$D7FF` as well as `$E400`+. Add a test for `A` at origin `$D000`.

## 4. Disassembler in ROM

- [x] 4.1 Implement `DISLINE`: print one listing row for the address at `$29`/`$2A` through `COUT` and advance it. Use the same format as `cpu.Disassemble` (`$AAAA: ` + bytes padded to 10 + mnemonic/operand, and `.BYTE $xx` for undefined opcodes).
- [x] 4.2 Make `cmd_d` loop `DISLINE` over the range with 16-bit wrap and the one-row stop, instead of request 5. Delete `serviceDisassemble` and the request-5 case.
- [x] 4.3 Add a test that lists every documented opcode through the monitor and compares each row with `cpu.Disassemble`. Keep the existing D scenarios passing.

## 5. Mini-assembler in ROM

- [x] 5.1 Implement `ASMLINE`: parse the mnemonic and operand from the line buffer, pick the mode as in design decision 3, encode at `$29`/`$2A`, and set C on error. Leave memory unchanged on error.
- [x] 5.2 Make the colon-mnemonic path, the line-entry continuation, and the hex-deposit path in `monitor.asm` use `ASMLINE` and the existing hex parser, and print the echo and `$next: ` in ROM, instead of request 6. Delete `serviceAssemble`, `hexifyAsmOperand`, `payloadFromLine`, and the request-6 case.
- [x] 5.3 Add tests: zp versus absolute, every addressing mode, branch forward/back/out of range, and that no YIELD request is made for D or line assembly. Add a round-trip test: assemble each documented instruction's listing text through the monitor and compare the bytes.

## 6. S/L arguments and start page

- [x] 6.1 Make `serviceSave` and `serviceLoad` read start and end from `$29`–`$2C` and the path from the buffer at `$3C`. Remove `parseAddress` and `splitToken` if nothing else uses them.
- [x] 6.2 Have `StartWindow` run the firmware `COLDCLR` (`PACKCOL = $70`, `KCLS`, cursor home) instead of writing the page and cursor from Go. A terminal attach does not clear.

## 7. CLS command

- [x] 7.1 Implement `CLSCMD` in monext: `KTEXT`, `PACKCOL = $70`, `KCLS`, `print_state`, CR. Match `CLS` with optional trailing spaces in `dispatch` before the address path.
- [x] 7.2 Add tests and a Godog scenario: CLS clears in `$70`, puts the register line on row 0 and `* ` on row 1, leaves bitmap mode, keeps the operator registers, and a bare `C` still examines `$000C`.

## 8. Integration

- [x] 8.1 Update `rom/monitor.asm` header comments and the README monitor command list (`CLS`).
- [x] 8.2 Run `make test`, `make lint`, and `make bdd`. Coverage must stay at least 90% on the listed packages.

## Workflow follow-up

- Archive the change after merge so the `hex-monitor` deltas land in the main spec.
