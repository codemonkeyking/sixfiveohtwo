# Spec Delta

## MODIFIED Requirements

### Requirement: C can call LINE
`include/six.h` MUST declare `k_line(x0, y0, x1, y1, color)`, and `lib/six/kernal.s` MUST provide `_k_line`.

#### Scenario: The clock draws with it
- **WHEN** `examples/bin/clock.c` is built
- **THEN** it draws its rim, ticks, and hands with `k_line` and carries no line routine of its own
