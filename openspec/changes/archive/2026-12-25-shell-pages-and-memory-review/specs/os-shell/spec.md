# Spec Delta

## ADDED Requirements

### Requirement: The shell has a part that programs may overwrite
The part of the shell at `$C800`–`$CFFF` MUST be free for a program to overwrite while it runs, and every command MUST work at the next prompt, also after the program was stopped or its load failed. What a program leaves there need not survive the return to the prompt.

#### Scenario: A program fills the stack area
- **GIVEN** a program that writes every byte of `$C800`–`$CFFF` and returns
- **WHEN** the operator runs it, and then `ls *.asm`
- **THEN** the matching names are listed

#### Scenario: A stopped program
- **GIVEN** a program that writes every byte of `$C800`–`$CFFF` and then stops on an unknown opcode
- **WHEN** the operator types `ls` at the next prompt
- **THEN** the directory is listed

## MODIFIED Requirements

### Requirement: The machine boots the shell from /bin/sh
Booting with a mounted root MUST load `/bin/sh` (an image, else `/bin/sh.asm`) to `$BB00`–`$CFFF` and jump to it, and the prompt MUST appear as before. The part at `$BB00`–`$C7FF` MUST stay resident while programs run, and a program MUST return to it with RTS. `SHELL` `$D91E`, `SHABORT` `$D921` and `SHWARM` `$D924` MUST keep their addresses and reach the shell's entries.

#### Scenario: Boot loads the shell
- **GIVEN** a root holding `bin/sh.asm`
- **WHEN** `six -root dir` boots
- **THEN** the screen shows the prompt `/$ `
- **AND** `$BB00` holds a `JMP`
