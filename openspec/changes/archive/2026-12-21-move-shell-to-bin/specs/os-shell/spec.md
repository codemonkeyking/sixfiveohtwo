# Spec Delta

## ADDED Requirements

### Requirement: The machine boots the shell from /bin/sh
Booting with a mounted root MUST load `/bin/sh` (an image, else `/bin/sh.asm`) to `$BB00`–`$C7FF` and jump to it, and the prompt MUST appear as before. The shell MUST stay resident while programs run, and a program MUST return to it with RTS. `SHELL` `$D91E`, `SHABORT` `$D921` and `SHWARM` `$D924` MUST keep their addresses and reach the shell's entries.

#### Scenario: Boot loads the shell
- **GIVEN** a root holding `bin/sh.asm`
- **WHEN** `go65 -root dir` boots
- **THEN** the screen shows the prompt `/$ `
- **AND** `$BB00` holds a `JMP`

### Requirement: Without a shell the monitor starts
Booting with a mounted root that has no loadable `/bin/sh` MUST print `no /bin/sh` or the load error and start the hex monitor. The monitor's `X` and `Q` MUST leave the session open at the monitor prompt while no shell is loaded.

#### Scenario: No /bin/sh
- **GIVEN** a root with no `bin/sh` and no `bin/sh.asm`
- **WHEN** the machine boots
- **THEN** the screen shows `no /bin/sh` and the monitor prompt `* `

#### Scenario: A broken /bin/sh
- **GIVEN** a `bin/sh.asm` that does not assemble
- **WHEN** the machine boots
- **THEN** the screen shows its error and the monitor prompt `* `

### Requirement: Programs cannot overwrite the shell
A program image or a host-built source MUST NOT write `$BB00`–`$C7FF`; the loader and the host MUST refuse it with `ENOEXEC` and `writes shell memory at $XXXX`, leaving memory unchanged. Only the boot load of `/bin/sh` MAY write that region.

#### Scenario: A program aimed at the shell region
- **WHEN** the operator runs a program whose image starts at `$BB00`
- **THEN** the shell shows `writes shell memory at $BB00` and keeps running
