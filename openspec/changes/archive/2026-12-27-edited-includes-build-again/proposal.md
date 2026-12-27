# Proposal

## Why

In native mode the shell compares a program only with its own source. After an edit of `h.h`, a `p.c` that includes it still runs the old build.

## What Changes

- `cpp` and `asm` list the files that they read, on request, in `.name.d` beside the source.
- The shell, `run` and `cc -u` build again when one of these is newer or missing, or when the last build stopped.
- The app comes with the lists of its programs.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `cc-driver`, `native-run`: what makes a build old.
- `native-assembler`, `mini-c-preprocessor`: `-d`.

## Impact

- `examples/src/cc/`, `examples/bin/{cpp,asm}.c`, `crates/osfs`, `crates/bundle`, `crates/six/src/install.rs`, ADR 0170, `docs/c.md`
