## ADDED Requirements

### Requirement: The window title names the loaded program
The text window MUST open titled `sixfiveohtwo`. When a file assembles through the monitor's `A path` or `RUN path`, or through `go65 file.asm`, the title MUST become `sixfiveohtwo - <name>`, where `<name>` is the file's base name without its extension. With several go65 files, the first file MUST name the window. The title MUST stay until another file assembles. A file that does not assemble MUST leave the title unchanged.

#### Scenario: RUN names the window
- **GIVEN** a monitor session in the text window
- **WHEN** the operator enters `RUN examples/hello.asm`
- **THEN** the window title is `sixfiveohtwo - hello`

#### Scenario: A names the window
- **GIVEN** a monitor session in the text window
- **WHEN** the operator enters `A examples/ttt.asm`
- **THEN** the window title is `sixfiveohtwo - ttt`

#### Scenario: A failed assembly keeps the title
- **GIVEN** a monitor session in the text window titled `sixfiveohtwo - hello`
- **WHEN** the operator enters `A bad.asm` and it does not assemble
- **THEN** the window title is still `sixfiveohtwo - hello`

#### Scenario: go65 names the window from the first file
- **WHEN** `go65 examples/orbits.asm` opens the text window
- **THEN** the window title is `sixfiveohtwo - orbits`
