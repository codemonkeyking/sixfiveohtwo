# Spec Delta

## ADDED Requirements

### Requirement: asm writes to -o when given
`asm -o out path.asm` MUST write the load image to `out` instead of the path with `.asm` removed, through `out.tmp` and a rename on success as before. Without `-o` the output path MUST be unchanged. A `-o` without a path, or any other extra argument, MUST print `usage: asm [-o out] file.asm` and write nothing.

#### Scenario: Write the image elsewhere
- **WHEN** the operator enters `asm -o hello.img hello.asm`
- **THEN** `hello.img` holds the image and no file `hello` is written
