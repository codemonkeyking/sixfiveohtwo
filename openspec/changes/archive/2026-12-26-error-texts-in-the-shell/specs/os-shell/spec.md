# Spec Delta

## ADDED Requirements

### Requirement: The host reports errors by number
When the host cannot find or open a file for the shell, it MUST report the error number and MUST NOT give its text: `IOBUF` MUST be empty after a failed `SYSEXEC` or `SYSLOAD`, and MUST hold only the path of a redirect that failed, or `pipe`. The shell MUST print the text that `SHERRT` has for the number. An error that a number cannot explain, such as one of the assembler, MUST still come as text in `IOBUF`.

#### Scenario: A path that does not exist
- **WHEN** a program calls `SYSLOAD` with the path `x/hi`, which does not exist
- **THEN** carry is set, A is 2 and `IOBUF` is empty

#### Scenario: The shell prints the text
- **WHEN** the operator enters `x/hi`, `mon ..` and `cat < nope.txt`
- **THEN** the shell prints `x/hi: No such file or directory`, `mon: ..: Is a directory` and `nope.txt: No such file or directory`

#### Scenario: An error of the assembler
- **GIVEN** a file `bad.asm` with the unknown mnemonic `LDQ`
- **WHEN** the operator enters `./bad.asm`
- **THEN** the shell prints `./bad.asm: unknown mnemonic: LDQ`

## MODIFIED Requirements

### Requirement: Without a shell the monitor starts
Booting with a mounted root that has no loadable `/bin/sh` MUST print `no /bin/sh`, followed by the load error when the file is there but cannot be loaded, and start the hex monitor. The monitor's `X` and `Q` MUST leave the session open at the monitor prompt while no shell is loaded.

#### Scenario: No /bin/sh
- **GIVEN** a root with no `bin/sh` and no `bin/sh.asm`
- **WHEN** the machine boots
- **THEN** the screen shows `no /bin/sh` and the monitor prompt `* `

#### Scenario: A broken /bin/sh
- **GIVEN** a `bin/sh.asm` that does not assemble
- **WHEN** the machine boots
- **THEN** the screen shows its error and the monitor prompt `* `
