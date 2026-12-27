# Proposal

## Why

`the_stick_of_the_window_reaches_the_program` waits without a deadline. One run was found still hanging from an earlier session.

## What Changes

- The operator of the window tests has a deadline of 60 seconds. Then it stops the program and closes the window, and the test fails with `the run did not end`.
- It holds for every test with a window, not only for this one. No behavior of the simulator changes.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

None.

## Impact

- `crates/six/tests/`. The hang did not come back in 5,600 runs of the test, 5,000 of them on a busy machine, so its cause is not known.
