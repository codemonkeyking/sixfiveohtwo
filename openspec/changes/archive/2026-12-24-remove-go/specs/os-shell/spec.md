# Spec Delta

## MODIFIED Requirements

### Requirement: The shell runs queued command lines
A program MUST be able to queue command lines (up to 16, 79 characters each) through a syscall, and the queue MUST be held in the machine's own memory (an aux bank), not by the host. The syscall MUST fail with `EFBIG` and leave the queue unchanged when the queue is full or the line is too long. When the program returns, the shell MUST echo and run each queued line in order as if typed, with redirection and pipes. The shell MUST discard the rest of the queue after a line that reports an error or whose program exits with a nonzero status, and MUST print a prompt after the last one.

#### Scenario: Two lines run
- **GIVEN** a program that queues `echo one` and `echo two`
- **WHEN** it returns
- **THEN** the screen shows both echoed lines and `one` and `two`

#### Scenario: A failure stops the queue
- **GIVEN** a queue of `nosuch` then `echo two`
- **WHEN** the shell runs it
- **THEN** it prints the `nosuch` error and does not run `echo two`

#### Scenario: The queue is full
- **GIVEN** 16 queued lines
- **WHEN** a program queues a 17th
- **THEN** the call returns `EFBIG` and the 16 lines run unchanged

#### Scenario: A long line is refused
- **WHEN** a program queues a line of 80 characters
- **THEN** the call returns `EFBIG` and nothing is queued

#### Scenario: A nonzero exit status drops the queue
- **GIVEN** a queue holding `echo two` and a program that exits with status 1
- **WHEN** the program returns
- **THEN** `echo two` does not run and the exit status byte reads 0 at the next prompt
