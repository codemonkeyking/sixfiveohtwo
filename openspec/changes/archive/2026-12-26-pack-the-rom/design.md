# Design

A script listed equal endings, equal sequences and needless jumps; reading the code around them gave the larger gains:

| Where | What |
|---|---|
| Monitor | One parser for the two addresses of a range; strings and words found by an index of one byte; the state line from strings |
| Kernal | Negation of 16 and 32 bits as routines for SMUL, SDIV and FPOLY |
| Kernal | `bitaddr` shifts right twice in place of left six times, and leaves out tests that cannot fail |
| Kernal | RND as the short form of the same xorshift |
| Kernal | WRAP, SCROLL and RSCROLL share their endings |
| Loader | One routine for the address in its two messages about a region |

Left alone: CHROUT, the sprite rows and the copy loops, where a call costs 12 cycles each time.

RND must not change its sequence, because recorded frames depend on it; a test compares all 65,536 seeds with the definition.
