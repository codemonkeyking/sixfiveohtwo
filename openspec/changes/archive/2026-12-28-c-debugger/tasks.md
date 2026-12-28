# Tasks

Each test is written first and seen to fail.

## 1. Lines without a session

- [x] 1.1 In `crates/assemble/tests`, test that `listing` tells the first instruction behind each mark and the labels of segments; then add both. Verify that the coverage tests still pass
- [x] 1.2 New crate `crates/debug`: test that a small C program, compiled with `mcc -g` and run on a computer without a session, stops at a line and says which one it is; then the table of lines and stops. Cover a line without code, one behind the last code, and a line in a segment
- [x] 1.3 Test `stop in`, `step` and `next`: into and over a call, a loop, recursion, a stop inside `next`, and a call of the library; then the steps
- [x] 1.4 Test the calls: two deep, through a pointer, into a segment, in an interrupt handler, after `exit`, and `JSR` in an `.asm` program; then follow them
- [x] 1.5 A scenario that pins `;@5` before `int a = f();`. `mcc` does this already, as a declaration is a statement to it

## 2. dbx in the shell

- [x] 2.1 In `crates/monitor/tests`, test that a debugged program gets frames, keys, a pace and a cycle count as without a debugger, and that nothing is asked without one; then the debugger in `Host::run`
- [x] 2.2 Test that a program which fills the memory, one that draws in hires, and one with the timer go on after a stop as if there had been none; then the swap of the memory
- [x] 2.3 Test the requests from 40 on, each with its errors, and that the image comes from the source and no file is written; then serve them
- [x] 2.4 `features/dbx.feature`: open, `stop at`, `stop in`, `status`, `delete`, `run` with arguments, `cont`, `step`, `next`, `where`, `list`, `quit`, a crash, Ctrl+C, and an unknown command; then `examples/bin/dbx.c`. Verify with `make bdd`
- [x] 2.5 ADR 0191 (the core, the swap, and why no part of the monitor) and its line in the index; `dbx` in `docs/os.md`, `docs/mini-c.md` and the README; the crate in `AGENTS.md`. Verify that the session shown in the docs prints what they say

## 3. Variables

- [x] 3.1 Measure what `mcc` has left in main memory and its last segment, and note it in the ADR
- [x] 3.2 Scenarios for the comments of parameters, locals, large locals, blocks, statics, globals, structs and unions, and for equal images with and without `-g`; then write them in `mcc`. Verify with `make tools` that it still builds itself to the same bytes, and that `make c-testsuite` passes as before
- [x] 3.3 In `crates/debug`, test the reader of these comments and the scope at an address, with equal names in nested blocks and reused struct numbers; then read them
- [x] 3.4 Test the values of each type, `*`, `&`, `[n]`, `.`, `->`, a null pointer, long arrays, and names that are not there; then the values
- [x] 3.5 Scenarios for `print` and the parameters in `where`, then both in `dbx`. Verify with `make bdd`, and add them to the docs

## 4. The editor

- [x] 4.1 New crate `crates/dap`: test JSON (escapes, numbers, nesting, bad and cut input) and the frames of messages (split, joined, over 1 MB, an HTTP request); then both modules
- [x] 4.2 Test a recorded conversation against a fake program: initialize, launch, breakpoints, stop, calls, scopes, variables, registers, memory, continue, steps, pause and disconnect; then the requests
- [x] 4.3 In `crates/six/tests`, test `-debug`: a host in the value, no `-root`, a port in use, and that it listens on `127.0.0.1` only; then the option and the thread
- [x] 4.4 Test over a real connection, headless: a C program and an `.asm` one from launch to exit status, a file outside the root, a busy shell, a lost connection at a stop, and a second editor after it; then connect it to the session
- [x] 4.5 `editors/vscode/` with `package.json`, `extension.js` and a README, and `make vscode` to install it. Verify by hand with F5 on `examples/mcc/structs.c`: a breakpoint, a step, a struct that opens, and the end. If no editor is at hand, say so and ask the user to try it
- [x] 4.6 ADR 0192 (JSON of our own, this computer only, launch types a command) and its line in the index; `-debug` in the README and `docs/testing.md`; the crate in `AGENTS.md`

## 5. Integration

- [x] 5.1 Measure `rails` in the window with `-debug` and a breakpoint that is never reached: it keeps its pace. Note the number in ADR 0191
- [x] 5.2 Update the slides `os`, `examples`, `glance` and `next`, check them rendered, and republish the changed files
- [x] 5.3 `make check`, `make c-testsuite` and `make functional` pass
