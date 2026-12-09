# Tasks

## 1. Firmware parse

- [x] 1.1 In `rom/monitor.asm`, after a colon payload that is not a complete hex-byte list, store the address in `$29`/`$2A` and yield `$28 = 6`. Keep successful hex deposit as today. Reject empty `800:`. Verify the assembled image still ends at or before `$F7EF` and `$F800` is kernal.

## 2. Host assemble

- [x] 2.1 In `monitor.js`, on yield 6, take the line after the colon, require one 3-letter mnemonic, rewrite bare hex numbers with `$`, assemble at the yield address, then print `disassemble` through `$FDED`. On assemble failure, print the existing invalid-command text through `$FDED` and write nothing. Wire `handleLine` and `startSession`. Verify `handleLine("800: LDA #01")` leaves `$0800=$A9`, `$0801=$01`, output `$0800: A9 01     LDA #$01`, A and CYC unchanged.
- [x] 2.2 Verify `handleLine("800: LDA #$00")` stores `$A9 $00`, `handleLine("800: A9 42")` still pokes without a listing, `handleLine("LDA #01")` and `handleLine("800: ZZZ")` error with `$0800` unchanged, and `handleLine("800:")` still errors.
- [x] 2.3 Add Cucumber scenarios in `features/hex-monitor.feature` for `800: LDA #01`, `800: LDA #$00`, hex deposit unchanged, bare `LDA #01`, and `800: ZZZ`. Verify `npm run test:bdd` covers those names.

## 3. Docs

- [x] 3.1 Add `800: LDA #01` to the README monitor table (operands are hex; optional `$`). Verify the command list names assemble.
- [x] 3.2 Add ADR 0037 (ROM yields colon mnemonics, host assembles and lists through COUT), update `docs/adr/README.md`. Verify 0037 is listed.

## 4. Integration

- [x] 4.1 Run `npm test`, `npm run lint`, `npm run test:bdd`, and `npm audit`. Verify they pass.

## 5. Line-entry continue

- [x] 5.1 In `rom/monitor.asm`, skip `JSR prompt` when `$1F` is nonzero. Empty `$0200` (`$3B = 0`) clears `$1F`. A nonempty line with no `addr:` while `$1F` is set copies `$20`/`$21` into `$29`/`$2A` and yields `$28 = 6`. Verify the image still ends at or before `$F7EF`.
- [x] 5.2 In `monitor.js`, on successful yield 6, print `$addr: ` plus instruction hex bytes and CR, then `$next: ` with no `*`. Set `$20`/`$21` to `next` and `$1F` nonzero. On assemble failure, clear `$1F` and print invalid-command. Do not clear `$1F` at the start of `handleLine`. Verify `handleLine("800: LDA #$42")` stores `$A9 $42`, output `$0800: A9 42` and `$0802: `, then `handleLine("RTS")` stores `$60` at `$0802` and prints `$0802: 60` and `$0803: `.
- [x] 5.3 Verify `handleLine("")` after that assemble leaves `$0802` unchanged and returns to `*`, `handleLine("ZZZ")` after assemble errors and closes line-entry, hex `800: A9 42` still has no listing and does not continue, and `handleLine("LDA #01")` on a reset cpu still errors.
- [x] 5.4 Update Cucumber assemble scenarios to the byte echo and add continue, empty-line, and bad-continue scenarios. Verify `npm run test:bdd` covers those names.
- [x] 5.5 Update the README assemble row and ADR 0037 for line-entry. Verify the README says assemble continues at the next address.
- [x] 5.6 Run `npm test`, `npm run lint`, `npm run test:bdd`, and `npm audit`. Verify they pass.

## Workflow follow-up

- Archive the change after the project's review requirements are satisfied.
