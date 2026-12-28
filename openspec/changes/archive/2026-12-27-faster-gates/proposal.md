# Proposal

## Why

`make check` took 2 minutes and 950 seconds of CPU on 10 cores. 546 of them went to the tests of the C examples and 166 to the features, and both mostly run `mcc` and `asm` in the machine. A profile showed a third of that time in `Devices::load`, which asked about the I/O page, the window of the banks and the RAM under the ROM at each load.

## What Changes

- Loads and stores of plain memory are told first, with one test of the switches. `mcc` compiles itself in 18 seconds of CPU, from 33.
- No test is left out, and none keeps its result for the next run.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

None. The machine does what it did.

## Impact

- `crates/computer/src/devices.rs`, `bank.rs`, `crates/monitor/src/terminal.rs`
