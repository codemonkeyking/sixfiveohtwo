# Design

- **Declarators.** The reader writes what it finds from the name outward (array of, function returning, pointer to) on a small stack and builds the type from the other end. A name at file scope with `(` directly behind it is a function, whose parameters become variables at once, because the text is read only once.
- **Function types** are a fifth kind in the type table. The count and types of the parameters are in bank 2 at `$7360`, 10 bytes a type, which was free. `()` is marked, and a call through such a type checks and converts nothing.
- **A call through a pointer** pushes the pointer, then the arguments, and calls `MCCALP`, which finds the pointer below them and jumps. `mcc` writes that routine only into programs that use it, so others do not grow.
- **Overlay segments.** A pointer is two bytes and cannot name a segment. So the address of `f` is always `P_f`: another name for `F_f` in a plain program, and in one with segments a stub in main memory that calls through `MCFAR`. Only functions whose address is taken get one. Rejected: three-byte pointers, which no struct or `void *` could hold.
- **Scopes.** A block remembers how many types, members, typedefs and enum constants there were and goes back to that. A search runs from the newest, so inner names hide outer ones.
- **Labels.** At the start of a statement the reader looks past a name for a `:`. That replaces the name that a statement read and left for the expression.
