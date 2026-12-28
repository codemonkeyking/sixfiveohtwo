# Design

ADR 0175 has the decisions. `log.c` is shared by the three tools and does nothing without `-p`. A tool counts each line that it reads, and asks for a dot at 128 lines, or 1,024 for `asm`, which reads the program twice: a line of the screen holds the dots of `mcc.c`, the largest source.

`stages.c` finds out which stages have to run before it queues the first, for the "of 3". A line that `-p` would make too long for the queue goes without.
