# Spec Delta

## ADDED Requirements

### Requirement: Both programs run alike without a window
Given the same options, environment, input and files, both `go65` programs MUST end with the same exit code, standard output and error text, and MUST leave equal files.

#### Scenario: Example that never ends
- **WHEN** both run `-headless -cycles 5000000` with the same example
- **THEN** the printed pages are equal

#### Scenario: Shell session
- **WHEN** both mount equal roots with `-root` and get the same lines
- **THEN** output and roots are equal

#### Scenario: Bad option
- **WHEN** both get an option they do not have, or a value that is no number
- **THEN** both print the same text and help and exit with 1

### Requirement: Both programs record alike
For the same run, both MUST write the same `-wav` file byte for byte and screenshots of the same size with equal decoded pixels, and MUST give ffmpeg the same options, frames and sound.

#### Scenario: Example with sound
- **WHEN** both run the same example with `-wav`, `-video` and `-screenshot`
- **THEN** the WAV files, the frames and the decoded pixels are equal

#### Scenario: Color with alpha
- **GIVEN** a program that gives a palette entry an alpha of 128
- **WHEN** both take a screenshot of the text page
- **THEN** the decoded pixels are equal, alpha included

### Requirement: Ctrl+C stops the program that the shell runs
SIGINT during a program that the shell runs MUST return to the prompt in both. At any other time it MUST end `go65`.

#### Scenario: Endless program
- **GIVEN** a shell session that runs an endless loop
- **WHEN** the process gets SIGINT
- **THEN** the shell prints `interrupted` and its prompt

#### Scenario: At the prompt
- **WHEN** the process gets SIGINT while the shell waits for a line
- **THEN** the process ends by the signal
