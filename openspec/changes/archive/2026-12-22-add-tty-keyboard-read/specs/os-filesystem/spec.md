## MODIFIED Requirements

### Requirement: tty writes to the screen
Writing to `/dev/tty` MUST draw on the screen even when output is redirected. Reading `/dev/tty` MUST return typed keys from the keyboard, CR as Return, waiting until at least one key is ready and returning the keys ready up to the buffer size. It MUST return 0 bytes when keyboard input ends or Ctrl+C is pressed, and when no keyboard is attached. Reading it MUST NOT depend on redirected input.

#### Scenario: tty bypasses redirection
- **GIVEN** a program that writes `hi` to `/dev/tty`
- **WHEN** it runs as `prog > out.txt`
- **THEN** `hi` appears on the screen and `out.txt` stays empty

#### Scenario: tty returns typed keys
- **GIVEN** a program that reads `/dev/tty` and the user types `a` then Return
- **WHEN** the program reads
- **THEN** it receives `a` and `$0D`

#### Scenario: tty ignores redirected input
- **GIVEN** a program that reads `/dev/tty` and runs as `prog < in.txt`
- **WHEN** the user types `x`
- **THEN** the read returns `x`, not bytes of `in.txt`

#### Scenario: Keyboard input ends
- **GIVEN** host input is exhausted
- **WHEN** a program reads `/dev/tty`
- **THEN** the read returns 0 bytes
