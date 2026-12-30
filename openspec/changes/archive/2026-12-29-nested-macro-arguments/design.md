# Design

## Context

`cpp` has one buffer, `pool`, used as a stack whose top is `ptop`. `expand_text()` writes its result from `pool + ptop` on, but moves `ptop` only when it is done. A macro call within that text makes `callmacro()` put its text and arguments at the same `ptop`, over the result so far.

## Goals / Non-Goals

**Goals:** nested calls keep what was captured, with the memory that `cpp` has.

**Non-Goals:** other limits of `cpp`, such as 8 macros inside one another or arguments of 256 characters.

## Decisions

- **`callmacro()` moves `ptop` over the captured text first**: after `save = ptop`, `if (cap != 0) ptop += caplen;`. While text is captured, `cap` is always `pool + ptop` there, as each call puts `ptop` back at its end. The existing `ptop = save` undoes the move, and what the call returns goes to `xbuf`, not to the pool.
- Rejected: moving `ptop` in `outc()` with each character. It runs for every one, and `expand_text()` and its callers count on `ptop` at the start of the result.
- Rejected: a second buffer for captured text. `cpp` has little room below the shell ([ADR 0110](../../../docs/adr/0110-shell-in-bin.md)).

The change was tried in a copy: the four scenarios of the spec hold, `cpp` builds itself, and its image has 33,501 bytes instead of 33,458.

## Risks / Trade-offs

- [Nested calls take more of the pool, so a deep one may now stop with `macros nest too deep`] → before, it lost text instead. The 21 programs that were tried still pass.
- [An image that depended on the lost text would change] → `make tools` builds the tools until nothing changes, and `make check` has the recorded screens of the examples.
