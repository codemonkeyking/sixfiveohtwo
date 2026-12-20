# Proposal

## Why

`mcc` compiles its own source, but the result is about 84,800 bytes against the 47,104 a program can use, so the self-compiled compiler cannot load. Measured on the generated assembly: 74,700 bytes of code, 5,200 of data, 8,100 of globals after the image. About two thirds of the code is a handful of idioms (constants, global and local loads, pushes, truth tests). Fusing those saves about 28%, which is not enough, so the rest must come from running part of the code out of aux memory.

## What Changes

- **Compact output.** The generator keeps one pending operand and emits fused runtime helpers (`push a constant`, `load a global word`, `load a local`, `jump if false`, binary operators with a byte constant) instead of the four-instruction spellings. A cast of a constant is folded away. The behavior of compiled programs does not change.
- **Overlays.** `mcc -overlay file.c` writes the functions into segments of at most 20 KB that live in aux banks and run from one window in main memory. A call into a function that is not in the segment being run goes through a far-call stub that copies the segment into the window and copies the caller's segment back on return. Without the flag the output is the same single image as today.
- **Assembler and loader.** A new `.overlay n` directive assembles the following code as segment `n` at the window address. The assembler returns the segments, and loading a program (`./x.asm`, `SYSEXEC`, `SYSLOAD`) stashes them into the overlay store before it runs.
- **mcc's own tables.** The macro text area shrinks and the string pool stays low, so bank 2 and bank 3 keep their upper halves free for overlays.
- **Milestone.** The self-compiled `mcc` (built with `-overlay`) loads, runs, and compiles `hello.c` to the same assembly as the cc65-built `mcc`. Compiling itself with itself to a fixed point is the next change.

## Capabilities

### New Capabilities

### Modified Capabilities
- `mini-c`: compact generated code, the `-overlay` option, and the self-compiled compiler running.
- `assembler`: the `.overlay` directive and the segments it returns.
- `os-filesystem`: loading a program stashes its overlay segments before it runs.

## Impact

`examples/src/mcc/gen.c`, `parse.c`, `bin/mcc.c`, `examples/lib/mcc/crt.asm` (helpers, far-call stub), `internal/assemble`, `internal/osfs`, `internal/computer` (a hook to write a bank), `features/`, ADR 0091, `docs/mini-c.md`, `docs/memory-map.md`, `docs/os.md`, and the deck slides.
