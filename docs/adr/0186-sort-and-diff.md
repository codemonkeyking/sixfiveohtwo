# 186. sort and diff in C

Date: 2026-12-27

## Status

Accepted

## Context

The shell had `grep`, `wc` and `head`, but nothing that puts lines in order or compares two files. A script can ask an exit status now ([ADR 0185](0185-blocks-in-the-shell.md)), so `diff -q` is useful there. The other commands are in assembly; these two have tables and algorithms, and a heap is there ([ADR 0166](0166-a-heap-for-c.md)).

## Decision

- **Both are in C**, as sources in `/bin`, with tests of their rules in `examples/test/`.
- **`sort` keeps the text and two tables of pointers in the heap** and merges back and forth between the tables. The order is stable, so `-n` keeps equal numbers as they came. `-n` compares digits, not 16-bit values, as sizes and dates are longer.
- **`diff` keeps the texts in banks 2 and 3**, up to 64 KB each, as both did not fit in main memory beside the tables. The bitmap pages are free while the shell shows text. Only 7 bytes for a line are in the heap.
- **`diff` looks for the fewest changes** with the method of Myers (1986) that works from both ends and then on each side of the middle, as it needs memory for the steps and not for their square. Lines that the other file does not have are left out before. A part that takes more than 100 steps from each end counts as changed as a whole. Rejected: a table of all pairs of lines, which takes 1 MB for two files of 1,000 lines.
- **The output is the old format**, which `patch` reads. Left out: `-u`, directories, `sort -k`, and sorting what does not fit in memory.
- **`fread` from `stdin` gives new lines for returns**, as `fgetc` did. Only the first byte of each block was changed, so a pipe into `sort` was one long line.

## Consequences

- 700 lines of 17 KB sort in 11 million cycles, 11 seconds at 1 MHz. `diff` of two such files with nine changes gives what the `diff` of macOS gives.
- Two files of 700 lines in different orders are the worst case, and take minutes.
- `diff` clears what a program left on the hires pages.
- The images of all C tools changed, as they have `fread`.
