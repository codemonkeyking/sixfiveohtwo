# 171. A name keeps the length of its first use

Date: 2026-12-27

## Status

Accepted

## Context

The first pass of both assemblers counts an address with an unknown name as three bytes. The second pass knew every name, and wrote two bytes when the value fitted the zero page. `LDA later` above `later = $10` so moved every label behind it by one, and a `JMP` or `JSR` to them went to the wrong place without a word. `LDA <label` with a label below did the same, and so did a name whose value changed in the source, as the second pass saw only the last value.

## Decision

- **A name that an address uses above its definition is long everywhere.** The first pass marks it, and both passes ask for the mark, also below the definition. A branch, an immediate or an indirect operand has one length and marks nothing.
- **Where there is no long form**, as for `STY later,X`, the error is `must be defined above`.
- **A name has one value.** The same value twice is fine, as when a constant is in the source and in an include. Another value is `defined twice`.

Rejected: refusing every use above the definition, because the long form is right and only a byte longer; and deciding use by use, because the second pass would then have to know what the first one had seen at each line.

## Consequences

- A constant of the zero page belongs above its uses, or they are all a byte longer and a cycle slower.
- No source in the repository changes: the ROM and the tools have the same bytes as before.
- Two labels with one name, which used to mean the last one, are now an error.
