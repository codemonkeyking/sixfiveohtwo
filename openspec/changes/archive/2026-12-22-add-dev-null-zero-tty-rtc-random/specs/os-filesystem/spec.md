## ADDED Requirements

### Requirement: /dev holds null, zero, tty, rtc and random
The OS file system MUST provide `/dev/null`, `/dev/zero`, `/dev/tty`, `/dev/rtc` and `/dev/random` whatever the mounted root holds. `readdir` of `/dev` MUST list them as files of size 0 after the standard streams.

#### Scenario: Listing /dev
- **WHEN** the shell runs `ls /dev`
- **THEN** it lists `stdin`, `stdout`, `stderr`, `null`, `zero`, `tty`, `rtc` and `random`

### Requirement: null discards and zero supplies zeros
Reading `/dev/null` MUST return 0 bytes at once. Reading `/dev/zero` MUST fill the whole buffer with `$00`. Writing to either MUST succeed and store nothing.

#### Scenario: Reading zero
- **WHEN** a program reads 16 bytes from `/dev/zero`
- **THEN** it gets 16 bytes of `$00`

#### Scenario: Writing null
- **WHEN** a program writes 5 bytes to `/dev/null`
- **THEN** the write succeeds and nothing appears on the screen or in a redirect file

### Requirement: tty writes to the screen
Writing to `/dev/tty` MUST draw on the screen even when output is redirected. Reading `/dev/tty` MUST return 0 bytes.

#### Scenario: tty bypasses redirection
- **GIVEN** a program that writes `hi` to `/dev/tty`
- **WHEN** it runs as `prog > out.txt`
- **THEN** the screen shows `hi` and `out.txt` does not hold it

### Requirement: rtc and random are read-only
Reading `/dev/rtc` MUST return the local time as `YYYY-MM-DD HH:MM:SS` and LF, captured when the device was opened, and 0 bytes after that. Reading `/dev/random` MUST return bytes produced by the kernal `RND`. Opening either for write MUST fail with `EACCES`.

#### Scenario: Reading the time
- **WHEN** a program opens `/dev/rtc` and reads 32 bytes
- **THEN** it gets 20 bytes matching `YYYY-MM-DD HH:MM:SS` and LF

#### Scenario: Writing random
- **WHEN** a program opens `/dev/random` for write
- **THEN** the open fails with `EACCES`

### Requirement: Redirects accept /dev/null
`> /dev/null` MUST discard the program's output and `< /dev/null` MUST give it empty input. Redirects to or from the other new devices MUST fail before a program runs.

#### Scenario: Discarding output
- **WHEN** the shell runs `cat a > /dev/null`
- **THEN** nothing is printed and no file is created
