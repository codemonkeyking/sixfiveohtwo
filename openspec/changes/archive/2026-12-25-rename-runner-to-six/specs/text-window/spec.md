# Spec Delta

## MODIFIED Requirements

### Requirement: The window title follows the loaded file
The text window MUST open titled `sixfiveohtwo`. When a file assembles through `six file.asm`, or the shell loads or runs a program, the title MUST become `sixfiveohtwo - <name>`, where `<name>` is the file's base name without its extension. With several files given to `six`, the first file MUST name the window. The title MUST stay until another file is loaded or run. A file that does not load MUST leave the title unchanged.

#### Scenario: A shell program names the window
- **GIVEN** a shell session in the text window with root `examples/`
- **WHEN** the operator enters `./hello.asm`
- **THEN** the window title is `sixfiveohtwo - hello`

#### Scenario: A failed load keeps the title
- **GIVEN** a shell session in the text window titled `sixfiveohtwo - hello`
- **WHEN** the operator enters `./bad.asm` and it does not assemble
- **THEN** the window title is still `sixfiveohtwo - hello`

#### Scenario: `six` names the window from the first file
- **WHEN** `six examples/orbits.asm` opens the text window
- **THEN** the window title is `sixfiveohtwo - orbits`
