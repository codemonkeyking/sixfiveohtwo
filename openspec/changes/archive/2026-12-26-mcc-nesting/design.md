# Design

**Precedence climbing** in place of one function call for each level: `level(lv)` reads an operand, then goes on while the next operator is of level `lv` or tighter, and calls itself for the right side only. The order of parsing and of the output does not change, so the other tools' images stay the same, byte for byte.

**A budget, not the stack pointer.** C cannot read S. The functions that recurse add the bytes that their calls take and fail past 210. Measured with a probe in the processor, 20 bytes or more were left at that limit.
