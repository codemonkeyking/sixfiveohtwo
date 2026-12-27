# Proposal

## Why

In native mode, the default in a window, the first run of a program ignores its pipe and redirect: `prog > file` writes to the screen, and the second time to the file.

## What Changes

- After the build the shell runs the command again as it was typed, with its pipe, redirects and wildcards.
- A source from the future ends with `cannot build`, and not in an endless loop.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `native-run`: what runs after a build.

## Impact

- `examples/bin/sh.asm`, `examples/bin/run.c`, bank 1 `$FB00`, ADR 0165, `docs/c.md`, `docs/memory-map.md`
