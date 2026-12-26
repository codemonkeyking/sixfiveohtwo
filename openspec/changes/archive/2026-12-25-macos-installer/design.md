# Design

## Context

See proposal.md for the why. What was found and tried while planning:

- `make run` needs the checkout for three things: `examples/` as the root, `include/` for `.include`, and `tools/cc65` to build the images of `run`, `cc`, `asm`, `cpp` and `mcc` the first time (ADR 0100).
- With those five images in `/bin`, `six` started in `/` with no cc65 built all 43 other programs in `examples/`, `examples/bin/` and `examples/mcc/` in the machine. The root then has 2.5 MB.
- The host assembles `/bin/sh.asm` and `/bin/splash.asm`, whose `../../include/os.asm` is a host path beside the root (`~/Documents/include` here). With `/bin/sh` and `/bin/splash` as images, made by `asm` in the machine, a root boots with the include directory elsewhere.
- `run` compares whole seconds, and skips a stage whose output is not older than its input.
- 19 of the 85 crates in the program have no license text in their package, all MIT or with MIT as a choice: 18 of the `objc2` family and `dasp_sample`.
- This Mac has no signing identity. CI runs on Linux only.

## Goals / Non-Goals

**Goals:** nothing changes for a run from a checkout; what decides about the user's files is plain code tested on Linux; no `unsafe`.

**Non-Goals:** a universal binary, a release workflow, self-update, a change to how the host assembler finds includes.

## Decisions

- **`six` itself is the app's executable.** Without arguments, in `*.app/Contents/MacOS` with `Contents/Resources/root` beside it, it runs as `-root ~/Documents/six -build native` with the bundle's `include` directory. Rejected: a shell script as the executable, which gets the Dock and the Documents permission wrong; a second program, which repeats `main.rs`. The bundle paths go in as arguments, so tests need no app.
- **The root is `~/Documents/six`**, as the user chose, for Finder and other editors. macOS 27.3 does not ask for access to a folder that the app made itself, only when `six` was there before; `Info.plist` gives the reason.
- **What was installed is recorded outside the root**, in `~/Library/Application Support/six/installed`: a digest of the bundle's list, then a SHA-256 and path per file. A start with the same digest and an existing root copies nothing. Otherwise, for each file of the bundle:

  | In the root | Recorded | Action |
  |---|---|---|
  | missing | no | copy |
  | missing | yes | leave deleted |
  | as recorded, or as in the bundle | any | replace if different, record |
  | anything else | any | keep |

  A missing root counts as nothing recorded. Files go through a temporary file and a rename, and the record is written last, so an interrupted start can be repeated. A symlink in the root is kept and never followed. Files dropped by a new version stay. Rejected: a read-only layer below the user's files, which `osfs` does not have; asking the user at each update.
- **A program is kept as a whole.** `name.img`, `.name.i` and `.name.asm` follow their source: if that is kept or deleted, they are left alone. Otherwise a newer image would hide the user's edit. All files of one start get the same time, so nothing is stale until the user edits it.
- **`crates/bundle` prepares the contents**, as a program for developers: it copies the tracked files of `examples/` and `include/`, compiles the five tools and `make` with cc65, builds `sh`, `splash` and every other program with `cc -u` in a machine without a window or pacing, writes the list, and draws the icon at the sizes of an iconset with `six_window::icon`. It works on Linux, so CI tests it. Programs build in parallel, each worker on its own copy of the root. Rejected: only shell script, which cannot be tested well.
- **`scripts/dmg.sh` does what needs macOS**: `iconutil`, `Info.plist` with the version of the workspace, `codesign`, `hdiutil`, and `notarytool` with `stapler` if asked. It builds in a new directory below `target/dmg` and moves the finished image into place.
- **Signing comes from two variables**: `SIX_SIGN_ID` (an identity in the keychain, `-` by default) and `SIX_NOTARY_PROFILE` (a keychain profile of `notarytool`). So no password passes through `make`. A Developer ID build uses the hardened runtime and a timestamp.
- **Licenses are collected by the build** from the packages that `cargo tree` lists for the target, and from the toolchain for Rust's library. The missing texts are committed under `crates/bundle/licenses/` from each project's repository, with cc65's from the V2.19 tag.
- **Dialogs use `/usr/bin/osascript`**, with the message as an argument and not as part of the script. Rejected: `NSAlert`, which needs more of AppKit on the main thread before the event loop runs.

## Risks / Trade-offs

- [macOS blocks a downloaded ad hoc app, and administrators can forbid the exception] → README steps; notarizing needs only the two variables.
- [macOS may ask for access to Documents, and after a refusal the app cannot start] → A dialog names the folder and the setting.
- [iCloud may sync `~/Documents/six` and evict files] → Reading fetches them again. A note in the README.
- [An edit to `/bin/sh.asm`, `/bin/splash.asm` or a tool's source does nothing until its image is rebuilt, as images come first] → `docs/os.md` gives the command.
- [Notarizing cannot be tried without an account] → The ADR says so; the check of the variables is tested.
- [CI does not build the app] → The contents and the start are tested on Linux, the rest by hand on macOS.
