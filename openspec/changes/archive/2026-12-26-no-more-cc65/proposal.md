# Proposal

## Why

`mcc` builds every C program of the machine by now, but cc65 is still needed to build `mcc` and the other tools, to run C in a headless session, and as the yardstick of the tests. It costs a checkout a host C compiler and a build of its own, and every program has to work with two compilers.

## What Changes

- **BREAKING**: cc65 goes, with `make cc65`, `make clib`, `lib/six/`, `include/six.h`, `include/sixsys.h`, `-cc65` and `$SIX_CC65`, and what only its library had: `<conio.h>`, `<unistd.h>`, `malloc`, `errno`, `fgets`, `stdin` and `six_sys`.
- The images of `mcc`, `cpp`, `asm`, `cc`, `run` and `make` are committed in `examples/bin`, built by themselves. `make tools` renews them, and a test compares them with their sources.
- `mcc` can compile itself: calls between overlay segments no longer fill the hardware stack.
- `-build host` builds C with the root's tools in a second machine, with a cache that goes by content.
- In native mode a program that is built already runs directly and keeps its pipes and redirects.
- The result of `main` is the exit status.
- `asm` needs 40% of the cycles it did.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `c-toolchain`, `c-runtime`, `native-run`: as above.
- `mini-c`, `mini-c-preprocessor`, `cc-driver`, `christmas-demo`, `os-filesystem`, `macos-app`, `copyright-audit`, `interval-timer`, `kernal-bitmap`, `wav-playback`: what they say of cc65 and its header.

## Impact

- `crates/{cc,osfs,six,bundle,features,examples,computer}`, `examples/{bin,src,lib}`, Makefile, CI, `scripts/gates.sh`, NOTICE
- ADR 0159, which supersedes ADR 0071 and ADR 0078, `docs/c.md`, `docs/mini-c.md`, `docs/six-h.md`, `docs/os.md`, the README and the slides
