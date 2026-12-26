# 150. An app for macOS, with the examples in Documents

Date: 2026-12-25

## Status

Accepted. Extends ADR 0100 and ADR 0149.

## Context

Running `six` took a checkout, `mise`, Rust and a build of cc65: `make run` reads the root from `examples/`, the include files from `include/`, and compiles `run`, `cc`, `asm`, `cpp` and `mcc` with cc65 the first time. Someone who only wants to use the machine should need one download.

Two findings shaped the app. With the images of those five tools in `/bin`, the machine builds every other example without cc65. But at its own speed the first build of `snake` takes over 6 minutes, and that of `xmas` over 26.

## Decision

- **`make dmg` builds `target/dmg/six-<version>-arm64.dmg`**, for Apple silicon and macOS 11 or later. The owner attaches it to a GitHub release by hand. Rejected for now: a universal binary, whose Intel half cannot be tried here, and a release workflow.
- **`six` itself is the executable of the app.** Without arguments, in a bundle with `Contents/Resources/root`, it boots the shell in `~/Documents/six` with the bundle's include files. With arguments it is the `six` of the command line. An error at the start is shown by `osascript`, which gets the message as an argument.
- **The root is a copy in `~/Documents/six`**, where the owner wants it: Finder and other editors reach it. `~/Library/Application Support/six/installed` records the digest of each file that was installed. A new version replaces files that are still as recorded, adds new ones, and leaves what the user changed, made or deleted. What `run` made from a source (`name.img`, `.name.i`, `.name.asm`) is left too if its source is, since a newer image would hide the user's edit. Links are not followed. All files of one start get the same time, so nothing is stale.
- **Every program comes built.** `crates/bundle` compiles the tools and `make` with cc65, and builds the rest with `cc -u` in a machine that nothing paces, several at once. `/bin/sh` and `/bin/splash` are images too, because the host would look for their include file beside the root, in Documents.
- **cc65 is not in the app**, but its runtime is part of the tools, so its license is. The app also holds the texts of every crate in the program and the notices of Rust's library. The build fails for a crate without a text; those that ship none are recorded in `crates/bundle/licenses/`.
- **The app is signed ad hoc.** `SIX_SIGN_ID` names a Developer ID and `SIX_NOTARY_PROFILE` a profile of `notarytool` in the keychain, so no password passes through `make`.
- **The program for the app is built apart**, in `target/dmg/cargo`, with the builder's home taken out of the paths that panics name. The script fails if the app still holds it.

## Consequences

- macOS blocks a downloaded copy until its user allows it in System Settings; the README says how. Notarizing would end that. It has not been tried, as there is no Developer ID.
- Tried by hand on macOS 27.3, from an image marked as downloaded: a first start, a program built with `cc`, an edited source, and a second version, which kept the edit and replaced the rest.
- macOS did not ask for access to Documents when the app made `~/Documents/six` itself, also after `tccutil reset`. It asked when the folder had been made by another program. After a refusal, the dialog names the folder and the setting, and nothing is copied.
- An image in `/bin` comes before a source, so an edit to `sh.asm`, `splash.asm` or a tool does nothing until its image is built again (`docs/os.md`).
- `crates/bundle` is tested on Linux too, with its programs, and like the C examples it counts for no coverage. CI does not run `make dmg`.
- Files that a new version no longer has stay in the user's root.
