## ADDED Requirements

### Requirement: /dev holds the standard streams
The OS file system MUST provide `/dev/stdin`, `/dev/stdout`, and `/dev/stderr` whatever the mounted root holds. `readdir` of `/dev` MUST list those three names as files of size 0. `mkdir`, `remove`, and write-opening `/dev` or a device not listed MUST fail.

#### Scenario: Listing /dev
- **WHEN** the shell runs `ls /dev`
- **THEN** it lists `stdin`, `stdout`, and `stderr`

### Requirement: stdout and stderr are write-only
Opening `/dev/stdout` or `/dev/stderr` for read MUST fail, and opening `/dev/stdin` for write MUST fail. Writing to `/dev/stdout` MUST append to the current redirect file or pipe when output is redirected, and MUST draw on the screen otherwise. Writing to `/dev/stderr` MUST always draw on the screen.

#### Scenario: A program writes its own output
- **GIVEN** a program that opens `/dev/stdout`, writes `hi`, and closes it
- **WHEN** it runs as `prog > out.txt`
- **THEN** `out.txt` holds `hi` and the screen does not

#### Scenario: stderr bypasses redirection
- **GIVEN** a program that writes `oops` to `/dev/stderr`
- **WHEN** it runs as `prog > out.txt`
- **THEN** the screen shows `oops` and `out.txt` does not hold it

### Requirement: stdin reads the current input
Reading `/dev/stdin` MUST return the redirect file or pipe's bytes, LF as Return, and 0 bytes at its end. Without redirected input it MUST return 0 bytes at once.

#### Scenario: Reading a redirected file
- **GIVEN** `in.txt` holds `ab`
- **WHEN** a program reads `/dev/stdin` and runs as `prog < in.txt`
- **THEN** it reads `ab` and then end of file

### Requirement: Redirecting to a stream leaves it unchanged
`> /dev/stdout`, `> /dev/stderr`, and `< /dev/stdin` MUST succeed and MUST leave output or input as it was. Any other redirect to or from a `/dev` name MUST fail before a program runs.

#### Scenario: Output to stdout
- **WHEN** the shell runs `cat a > /dev/stdout`
- **THEN** the bytes of `a` appear on the screen
