# Spec Delta

## ADDED Requirements

### Requirement: What follows a command waits for its build
When a command of a queued line has to be built, the rest of that line and the lines behind it in the queue MUST wait until the command has run. A build that fails MUST count as a command that fails, so that `;` and `||` go on. When more than 13 lines wait, the shell MUST print `too many commands` and not build.

#### Scenario: A list in the queue
- **GIVEN** native mode, `a.c`, which is not built, and a program that queues `./a.c ; echo b` and `echo c`
- **WHEN** the operator runs that program
- **THEN** `a.c` is built and runs, and after it `b` and `c` are printed

#### Scenario: A build that fails
- **GIVEN** native mode, `bad.asm`, which has an error, and a program that queues `./bad.asm || echo b`
- **WHEN** the operator runs that program
- **THEN** `b` is printed

### Requirement: A build does not change the status
A command that has to be built MUST see the `$?` that it would see if it was built already.

#### Scenario: The status of the command before
- **GIVEN** native mode, `/bin/echo.asm`, which is not built, and a command that ended with status 3
- **WHEN** the operator enters `echo $?`
- **THEN** `echo` is built, and `3` is printed
