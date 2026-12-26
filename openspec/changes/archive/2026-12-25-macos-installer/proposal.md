# Proposal

## Why

Running `six` takes a checkout, `mise`, Rust and a build of cc65. Someone who only wants to use the machine on a Mac should be able to download one file and double-click.

## What Changes

- `make dmg` builds a disk image with `six.app` for Apple silicon. It is dragged to Applications and needs nothing else installed.
- Opened with a double click, the app boots the OS shell in its window, with the icon of `six`.
- The shell's `/` is `~/Documents/six`, a copy of the examples that the app makes at the first start. A newer app updates the files the user has not touched and keeps the rest.
- The programs come already built. Built in the machine at its own speed, `snake` takes over 6 minutes and `xmas` over 26.
- cc65 is not shipped: `cc` in the machine builds C programs. The tools behind `cc` are images that cc65 built, so its license comes along with those of the crates.
- A problem at the start is shown in a dialog, as an app has no terminal.
- The app is signed ad hoc, so macOS blocks a downloaded copy until the user allows it once; the README says how. With a Developer ID given, `make dmg` signs with it and notarizes.

Not included: Intel Macs, a release workflow (the image is attached to a GitHub release by hand), automatic updates, installers for other systems.

## Capabilities

### New Capabilities

- `macos-app`: the app and its disk image: what they hold, how the app starts, and how it keeps the user's files.

### Modified Capabilities

- `project-readme`: the README says how to install the app and open it the first time.

## Impact

- `crates/six` (start as an app), a new crate `crates/bundle` that prepares what the app holds, `scripts/dmg.sh`, `Makefile`.
- `sha2`, which `crates/cc` uses already, for `crates/six`. No other new dependency in the program.
- ADR 0150, `NOTICE`, README, `docs/os.md`, `AGENTS.md`, and the status deck.
- No change to the 6502 code, the ROM or the memory map. A run from a checkout stays as it is.
