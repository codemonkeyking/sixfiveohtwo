## MODIFIED Requirements

### Requirement: string.h and stdlib.h
`<string.h>` MUST declare `strlen`, `strcpy`, `strcmp`, `strcat`, `strchr`, `strstr`, `memcpy`, `memcmp` and `memset` with their C89 results; `memcmp` MUST compare as unsigned bytes. `<stdlib.h>` MUST declare `exit(status)`, which MUST flush and close every open stream and return to the shell.

#### Scenario: String functions
- **WHEN** a program copies `"ab"` into a buffer, appends `"cd"`, and prints `strlen`, `strcmp("ab", "ac") < 0`, `strchr(buf, 'c') - buf` and `strstr(buf, "bc") - buf`
- **THEN** the screen shows `abcd`, `4`, `1`, `2` and `1`

#### Scenario: memcmp
- **WHEN** a program prints `memcmp("abc", "abd", 3) < 0`, `memcmp("abc", "abd", 2)`, `memcmp("\xff", "a", 1) > 0` and `memcmp("a", "b", 0)`
- **THEN** the screen shows `1`, `0`, `1` and `0`

#### Scenario: exit stops the program
- **WHEN** a program prints `a`, calls `exit(0)`, and then prints `b`
- **THEN** the screen shows `a` and not `b`
