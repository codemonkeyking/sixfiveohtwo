# Spec Delta

## MODIFIED Requirements

### Requirement: main receives argc and argv
A `main` declared `int main(int argc, char* argv[])` MUST receive the number of words on the command line and an array of pointers to them, NUL-terminated, followed by a null pointer. `argv[0]` MUST be the command word. Words MUST be split on spaces, and every word of the line, up to 126 after the command word, MUST be in the array. `int main(void)` MUST still work.

#### Scenario: Arguments
- **GIVEN** `args.c` that prints `argc` and then every `argv[i]` on its own line
- **WHEN** the operator runs `./args.asm one two`
- **THEN** the screen shows `3`, `./args.asm`, `one` and `two`

#### Scenario: More than eight arguments
- **GIVEN** the same program
- **WHEN** the operator runs `./args.asm 1 2 3 4 5 6 7 8 9 10`
- **THEN** the screen shows `11` and the last line is `10`
