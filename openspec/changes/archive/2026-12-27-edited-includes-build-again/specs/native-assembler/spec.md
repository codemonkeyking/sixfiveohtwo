# Spec Delta

## MODIFIED Requirements

### Requirement: asm writes to -o when given
`asm -o out path.asm` MUST write the load image to `out` instead of the path with `.asm` removed, through `out.tmp` and a rename on success as before. Without `-o` the output path MUST be unchanged. A `-o` without a path, or any other extra argument, MUST print `usage: asm [-d] [-o out] file.asm` and write nothing.

#### Scenario: Write the image elsewhere
- **WHEN** the operator enters `asm -o hello.img hello.asm`
- **THEN** `hello.img` holds the image and no file `hello` is written

## ADDED Requirements

### Requirement: -d lists what asm reads
`asm -d dir/name.asm` MUST also write `dir/.name.d`: the files that the source includes, at any depth, a name on each line and before the file is opened, and a line with a dot at the end. A name MUST start at `dir`, or with a slash. A run that fails MUST leave the list without the dot. Without `-d` it MUST NOT write a list.

#### Scenario: An include and what it includes
- **GIVEN** `src/p.asm`, which includes `../lib/one.asm`, which includes `two.asm`
- **WHEN** the operator enters `asm -d src/p.asm`
- **THEN** `src/.p.d` has `../lib/one.asm`, `../lib/two.asm` and a dot
