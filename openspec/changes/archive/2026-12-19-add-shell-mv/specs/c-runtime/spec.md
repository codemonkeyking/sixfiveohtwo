## MODIFIED Requirements

### Requirement: Files through stdio
`fopen` with modes `r`, `w`, and `a`, and `fread`, `fwrite`, `fgetc`, `fgets`, `fputc`, `fputs`, `fprintf`, `fclose`, `remove`, and `rename`, MUST work on paths inside the mounted root through the OS syscalls. `stdin`, `stdout`, and `stderr` MUST use the console. On failure a call MUST return its C error value, set `_oserror` to the OS error code (`ENOENT` 2, `EISDIR` 21, and so on), and set `errno` to the matching cc65 constant from `<errno.h>`, so `errno == ENOENT` and `strerror` work.

#### Scenario: Write and read back
- **WHEN** a C program writes `abc\n` to `t.txt` with `fopen`/`fputs`/`fclose`, then reads it with `fgets`
- **THEN** it reads `abc\n`
- **AND** the host file `t.txt` holds `abc\n`

#### Scenario: Missing file
- **WHEN** a C program calls `fopen("nope", "r")`
- **THEN** it returns `NULL`, `errno` is `ENOENT`, and `_oserror` is `2`

#### Scenario: Rename a file
- **GIVEN** a root holding `t.txt`
- **WHEN** a C program calls `rename("t.txt", "u.txt")`
- **THEN** it returns 0 and the host file `u.txt` exists while `t.txt` does not
