# Spec Delta

## MODIFIED Requirements

### Requirement: The OS shell occupies the editor's former ROM
Creating a computer MUST place the OS syscall image at `$D900`, starting with its syscall jump table and ending below `$F000`. The image MUST hold the syscall stubs, the queue syscall, the image loader and a boot stub, and MUST NOT hold the prompt, the built-in commands, the pipeline parser or the line editor. There MUST be no firmware editor and no monitor `E` command.

#### Scenario: Shell image placement
- **WHEN** a computer is created
- **THEN** memory `$D900` is a `JMP` opcode
- **AND** the image ends below `$F000`

#### Scenario: The shell is not in ROM
- **WHEN** a computer is created
- **THEN** ROM holds no prompt text, no built-in command table and no pipeline parser
