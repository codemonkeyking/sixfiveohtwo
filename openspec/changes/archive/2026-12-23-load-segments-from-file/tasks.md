# Tasks

Write each task's test first and see it fail for the expected reason. Run the full gates in group 6 only.

## 1. Seek

- [x] 1.1 In `internal/osfs`, test seek on a file (middle, start, past the end), `/dev/image`, a closed handle, a directory, a file open for writing and `/dev/zero`; then add it with `ESPIPE`. Tests pass.
- [x] 1.2 In `internal/computer`, test command 13 with a 24-bit position, a failure and no mounted root; then add it to the port, the `FileDev` interface and `internal/monitor/filedev.go`. Tests pass.
- [x] 1.3 Name the command in `include/os.asm`, and describe it in `docs/memory-map.md` and `docs/hardware.md`. `go test ./internal/computer ./internal/assemble` passes.

## 2. Loader and assembler

- [x] 2.1 In `internal/monitor/image_test.go`, test images with segments 6, 0 and 31, with segment 32, with a file segment over 16 KB and one cut short, comparing all of main memory and banks 2 and 3; then change the loader in `rom/shell.asm`, moving a text to another gap if it needs room. Tests pass, and no ROM routine or entry has moved.
- [x] 2.2 In `features/asm.feature`, change the `.overlay 6` error to `.overlay 32`, and add a source with segments 6 and 31 that matches the host's image and leaves no `.t??` file, also after an error; then change `examples/src/asm/enc.c` and `examples/bin/asm.c`. Scenarios pass.

## 3. Compiler and runtime

- [x] 3.1 Test `many.c` with `-overlay` and more than six segments, and the error for a 33rd; then use the one-bit scheme in `gen.c` and raise the limit. The assembly of a program with up to six segments differs only by the stubs, and the cc65 build of `mcc` still loads.
- [x] 3.2 Add `examples/lib/mcc/ovfile.asm` (open, walk, table, read, close) with the stubs `mcc` writes when it is not needed, and call it from `crt.asm`. The scenario of 3.1 now shows `sum 11175`, from `many.asm` and from the image of `asm`.
- [x] 3.3 Test `mcc -paged`: `many.c`; a hires program that checks its pixels and the rest of banks 2 and 3; a call after a change of directory; a call after a rename over the image; three open files; `exit` and `return` releasing the handle; close-all before a call; and a start from the monitor without a path. Then add the option and what the tests need. Tests pass.
- [x] 3.4 Log the cycles of a 16 KB load from the file and from a bank, and of compiling `hello.c` with a self-compiled `mcc` built with `-overlay`, in a Go test. The figures are in the ADR of task 5.1.

## 4. cc

- [x] 4.1 In `features/native-build.feature`, test `cc -paged`, both options together, and the new usage line; then change `examples/bin/cc.c` and `examples/src/cc/stages.c`. Scenarios pass.

## 5. Records

- [x] 5.1 Write `docs/adr/0130-segments-in-the-image-file.md` with the figures of 3.4, its lines in `docs/adr/README.md` and `AGENTS.md`, and a note in the status of ADR 0091 and ADR 0108. The links resolve.
- [x] 5.2 Update `docs/mini-c.md` (both options, when to use which, the handle, the resident limit, keeping callers beside callees), `docs/os.md` (the window, the loader) and `docs/memory-map.md` (which segments use banks 2 and 3). The commands in them work with `go65 -headless`.
- [x] 5.3 Update the slides `memmap`, `syscalls`, `hwfind`, `glance` and `next` where they describe this, render them, and republish only the changed files.

## 6. Integration

- [x] 6.1 Run `make test`, `make lint` and `make bdd`. All pass.
- [x] 6.2 In a copy of `examples`, run `cc -paged -o /bin/mcc3 bin/mcc.c` and compile `hello.c` with `mcc3`, under `go65 -headless`. The output is the same as that of `mcc`.
