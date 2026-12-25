# Proposal

## Why

While `six` has a window open, the Dock on macOS shows the generic `exec` picture of a bare program, and Linux shows no picture or a default one. `six` should be recognizable there.

## What Changes

- `six` gets an icon in the look of the startup screen: a glowing cyan `65` over an orange horizon and a grid, on a dark tile with round corners.
- On macOS the Dock shows it while the window is open.
- On Linux with X11 the window carries it, for the title bar and the task bar.
- Runs without a window stay as they are.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `text-window`: the window has an icon.

## Impact

`crates/window`. New direct dependencies for macOS only: `objc2-app-kit` 0.3.2 (new to `Cargo.lock`), and `objc2`, `objc2-foundation` and `png`, which are there already. ADR 0149, `NOTICE`, README and the status deck. No change to the machine, its ROM or the memory map.
