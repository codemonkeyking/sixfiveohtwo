# Design

ADR 0173 has the decisions. `gen.c` had one pending operand and a push that waits. It gets a third thing that waits, behind both: a change of the value (cut to a byte, extend the sign, `!`, or make it 0 or 1). A test or a store that does not need the change drops it.

`truth` says that the value is 0 or 1 and that the zero flag has it. Everything that writes a load or a label clears it.
