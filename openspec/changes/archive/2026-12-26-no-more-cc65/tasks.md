# Tasks

## 1. Tools that build themselves

- [x] 1.1 Find why the self-compiled `mcc` never ends, and give far calls a stack of their own
- [x] 1.2 Make `asm` faster and the memory manager copy plain memory at once; verify with `asm.feature` and the times
- [x] 1.3 Test the exit status of `main`, then return it
- [x] 1.4 Add `make tools` and the test that compares the images, and commit the images

## 2. Without cc65

- [x] 2.1 Record digests of the examples from both builds, and compare with those
- [x] 2.2 Test and write the compiler of `-build host` with its cache
- [x] 2.3 Test that a fresh image runs directly, and that a tool with segments counts as installed
- [x] 2.4 Move `six`, the app, the features and the example tests to it
- [x] 2.5 Keep the music of `xmas` in time

## 3. Remove and document

- [x] 3.1 Remove cc65 from the Makefile, CI, the gates, NOTICE, `lib/` and `include/`
- [x] 3.2 ADR 0159, `docs/`, the README, the backlog and the slides
- [x] 3.3 Run `make tools` and `make check`
