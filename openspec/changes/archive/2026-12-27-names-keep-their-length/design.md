# Design

ADR 0171 has the decisions. The first pass marks a name when an address uses it before it has a value; the mark stays, and both passes ask for it. So neither pass has to know where it is in the source. `asm` keeps the mark in a free bit of the name's length.
