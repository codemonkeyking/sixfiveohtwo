# Spec Delta

## MODIFIED Requirements

### Requirement: The app needs nothing else
The app MUST run on an Apple silicon Mac with macOS 11 or later without Rust, `mise` or a checkout, and whatever its working directory is.

#### Scenario: Build a C program
- **GIVEN** a Mac without the repository
- **WHEN** the user enters `cc -o hi hello.c` and then `./hi` in the app
- **THEN** the program is built in the machine and prints `HELLO`

### Requirement: The licenses come along
The app MUST hold the license of `six`, `NOTICE`, and the license texts of everything outside that is part of it: the crates, Rust's library and the font. `make dmg` MUST fail if a crate's text is missing.

#### Scenario: Crate without a text
- **WHEN** a crate in the program has no license text and none is recorded for it
- **THEN** `make dmg` fails and names the crate
