# Spec Delta

## ADDED Requirements

### Requirement: Programs hold only the library they use
A program built by `mcc` and `asm` MUST hold only those routines of the library that it or a routine in it uses. Including a header without using it MUST NOT change the size of the image. The buffers of the streams MUST take memory only in a program that uses `fopen`.

#### Scenario: Only a header
- **WHEN** a program includes `<stdio.h>` and does nothing
- **THEN** its image is as long as without the include

### Requirement: The library is packed from its sources
`make tools` MUST make `examples/lib/mcc/*.asm` from `examples/src/lib/*.asm`, and a test MUST fail when they do not agree.

#### Scenario: A source has changed
- **WHEN** someone changes `examples/src/lib/stdio.asm` and not `lib/mcc`
- **THEN** a test says `run make tools`
