# Spec Delta

## ADDED Requirements

### Requirement: abc turns abc notation into tables for tune.h
`abc file` MUST print, for each tune of the file, the ticks of a unit and a table for each voice as C, or as `asm` source with `-s`. The unit MUST be the longest that all lengths are a multiple of. It MUST know the fields `X`, `T`, `M`, `L`, `Q`, `K` and `V`, key signatures with their modes, accidentals up to the bar, octaves, lengths, broken rhythm, ties, tuplets, rests, repeats and first and second endings, and MUST skip chord names, decorations, grace notes and words. Of a chord it MUST take the first note. What it does not know MUST be an error with the file and line.

#### Scenario: A tune with a key and a repeat
- **WHEN** a tune in G major has `|: F2 G/A/ :|`
- **THEN** the table has F sharp, G and A with lengths 4, 1 and 1, twice

#### Scenario: Not abc
- **WHEN** a line of notes has `$`
- **THEN** `abc` prints the file, the line and the character, and its status is 1
