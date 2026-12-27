# Proposal

## Why

The checks run on Linux only. The Dock tile, the speaker on CoreAudio and the disk image are built nowhere but on the owner's Mac, so a break shows there first. The workflow also names its actions by tag, which their owner can move to other code.

## What Changes

- A fourth check, `macos`, runs clippy over the workspace on a Mac, tests what the app holds, and builds the app with `make dmg`. It runs when `lint` does.
- The actions are named by commit, with the tag as a comment.
- The ruleset of `main` stays as it is: the owner decides whether `macos` is required.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `pull-request-checks`: the check on macOS, and pinned actions.

## Impact

- `.github/workflows/pull-request-checks.yml`, ADR 0163
