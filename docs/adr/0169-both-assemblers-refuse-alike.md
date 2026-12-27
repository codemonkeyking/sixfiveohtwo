# 169. Both assemblers refuse the same lines

Date: 2026-12-27

## Status

Accepted

## Context

`crates/assemble` and `asm` write the same bytes for a source that is right ([ADR 0096](0096-native-assembler.md)). For a source that is wrong the host assembler wrote something odd without a word: opcode `$00` for a mode that does not exist, the low byte of a value that is too large, code before the first origin at address 0. `asm` refused most of that, and took other lines that the host refused.

## Decision

Both refuse the same lines, with the same words.

- **A mode that the instruction lacks** is `unknown mnemonic`. A branch takes only an address, so `BNE there,X` is one of these.
- **A value over a byte** does not fit an immediate, an indirect operand or a `.byte`. Write `<` or `>` for a part of it.
- **A number over 16 bits** is refused wherever it stands. The sum in `name+offset` still wraps, because `name+65535` is how a source goes back by one.
- **Addresses only go up**, from the first origin to `$FFFF`. A source without an origin starts at `$0A00` on the host too.
- **With overlays, main memory ends below the window**, wherever its sections are.
- **`.need` wants names**, `.endneed` wants nothing, `.overlay` wants digits from 0 to 31, and a macro wants all its arguments.

`GO` stays with the host, because no image can hold it. The limits of the machine stay with `asm`: lines of 199 characters, names of 31, 16 macros.

Rejected: letting only the host write its sections in any order. It has all of memory to write to, but then a source that works on the host fails in the machine, and two sections could overwrite each other without a word.

## Consequences

- The sources of the ROM have their sections in the order in which they are read, not that of their addresses. `six_rom::sorted` puts them in order for both assemblers.
- A test gives both assemblers 400 odd lines from a fixed seed, and compares what they say.
