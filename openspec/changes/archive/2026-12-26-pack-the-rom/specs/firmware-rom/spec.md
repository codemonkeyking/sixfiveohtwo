# Spec Delta

## ADDED Requirements

### Requirement: Equal code in the ROM is shared
Routines of one ROM source that begin or end the same way MUST share that code, unless they run once per character, pixel or sprite row. Of `$D000`–`$FFFF` at least 1,292 bytes MUST be free, less what later changes record in the free-ROM test.

#### Scenario: Room in the ROM
- **WHEN** the four images are assembled
- **THEN** at least 1,292 bytes of `$D000`–`$FFFF` are written by none of them

### Requirement: RND keeps its sequence
For every seed, RND MUST leave in `$0C`/`$0D` the seed after `x ^= x << 7`, `x ^= x >> 9`, `x ^= x << 8` on 16 bits, with a seed of 0 taken as 1, and its low byte in A.

#### Scenario: Every seed
- **WHEN** RND is called with each of the 65,536 seeds
- **THEN** the seed and A are those of the definition
