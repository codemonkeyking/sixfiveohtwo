# Spec Delta

## ADDED Requirements

### Requirement: memchr and strcspn
`<string.h>` MUST have `memchr(p, c, n)`, the first byte `c` in `n` bytes or 0, and `strcspn(s, set)`, the number of characters before the first one of `set`, for a string of up to 255 characters and a set of up to 8.

#### Scenario: Across a page
- **WHEN** a program searches 600 bytes for one that is the last
- **THEN** `memchr` returns its address, and 0 for 599 bytes
