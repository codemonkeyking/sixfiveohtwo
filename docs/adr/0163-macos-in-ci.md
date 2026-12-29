# 163. A check on macOS, and actions named by commit

Date: 2026-12-27

## Status

Accepted; when `macos` runs superseded by [ADR 0197](0197-macos-check-when-needed.md)

## Context

The checks ran on Linux ([ADR 0055](0055-headless-linux-ci.md), [ADR 0142](0142-rust-is-the-only-host.md)). What only macOS compiles, the Dock tile ([ADR 0149](0149-icon-on-the-dock-tile.md)), the speaker on CoreAudio and the disk image ([ADR 0150](0150-an-app-for-macos.md)), was built on the owner's Mac alone. The workflow named its actions by tag.

## Decision

- **A fourth check, `macos`**, on `macos-15`, which is Apple silicon: clippy over the workspace, the tests of the app's contents, and `make dmg`, signed ad hoc. It runs when `lint` does.
- **It runs no test of the window or the speaker.** A runner has no sound output, and a window may never come. Those tests run in the hook of a commit on the Mac.
- **The ruleset does not require it.** That is for the owner to change, once the check has proved steady.
- **Actions are named by the hash of a commit**, with the tag as a comment, and a test checks that. The owner of an action can move a tag to any code, but not a hash. Someone has to look for new versions now and then.

## Consequences

- A pull request that changes Rust takes as long as its slowest job; the Mac's builds the workspace twice, for clippy and for the app.
- A break of macOS code shows on the pull request.
