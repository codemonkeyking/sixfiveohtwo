# Spec Delta

## ADDED Requirements

### Requirement: The shell runs queued command lines
A program MUST be able to queue command lines (up to 16, 80 bytes each) through a syscall. When the program returns, the shell MUST echo and run each queued line in order as if typed, with redirection and pipes. The shell MUST discard the rest of the queue after a line that reports an error or whose program exits with a nonzero status, and MUST print a prompt after the last one.

#### Scenario: Two lines run
- **GIVEN** a program that queues `echo one` and `echo two`
- **WHEN** it returns
- **THEN** the screen shows both echoed lines and `one` and `two`

#### Scenario: A failure stops the queue
- **GIVEN** a queue of `nosuch` then `echo two`
- **WHEN** the shell runs it
- **THEN** it prints the `nosuch` error and does not run `echo two`

### Requirement: A program reports an exit status
The byte at `$AD` MUST be zero when a program starts. `exit(n)` in C MUST store the low byte of `n` there, and the shell MUST set it nonzero when it reports an error itself.

#### Scenario: exit stops the queue
- **GIVEN** a queue of `fails` then `echo two`, where `fails` calls `exit(1)`
- **WHEN** the shell runs it
- **THEN** it does not run `echo two`
