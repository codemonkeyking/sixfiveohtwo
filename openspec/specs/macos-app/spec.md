# macos-app Specification

## Purpose

Lets someone use `six` on a Mac by downloading a disk image and double-clicking an app, without a checkout or developer tools.

## Requirements

### Requirement: One command builds the disk image
`make dmg` MUST write `target/dmg/six-<version>-arm64.dmg`, holding `six.app` and a link to Applications. If a step fails, it MUST exit with an error and leave no image of that name.

#### Scenario: Build
- **WHEN** a developer runs `make dmg` on an Apple silicon Mac
- **THEN** the disk image exists, and mounted it shows `six.app` and Applications

#### Scenario: A program does not build
- **WHEN** an example cannot be built
- **THEN** `make dmg` fails naming it, and there is no disk image of that version

### Requirement: The app needs nothing else
The app MUST run on an Apple silicon Mac with macOS 11 or later without Rust, `mise`, cc65 or a checkout, and whatever its working directory is.

#### Scenario: Build a C program
- **GIVEN** a Mac without cc65 and without the repository
- **WHEN** the user enters `cc -o hi hello.c` and then `./hi` in the app
- **THEN** the program is built in the machine and prints `HELLO`

### Requirement: Opening the app boots the shell
Started without arguments, the app MUST boot the OS shell in the window, with `~/Documents/six` as `/`. Started with arguments, its program MUST behave as `six` does outside an app.

#### Scenario: Double click
- **WHEN** the user double-clicks the app
- **THEN** the window shows the startup screen and then the prompt `/$ `

#### Scenario: Arguments
- **WHEN** `six.app/Contents/MacOS/six -h` is run in a terminal
- **THEN** it prints the help and does not touch `~/Documents/six`

### Requirement: The app carries the icon
Finder MUST show the app with the icon that the window of `six` has.

#### Scenario: Applications folder
- **WHEN** the user looks at the app in Finder
- **THEN** its icon is the glowing `65`

### Requirement: Programs come built
Each example program in the root and in `/bin` MUST run from the first start without being built, and MUST be built again once its source is newer.

#### Scenario: First run
- **WHEN** the user enters `snake` after the first start
- **THEN** the game starts and no `cpp`, `mcc` or `asm` line is shown

#### Scenario: Edited source
- **WHEN** the user changes `/bin/date.asm` and enters `date`
- **THEN** it is assembled again and the change shows

### Requirement: The first start copies the examples
When `~/Documents/six` lacks files of the app's examples at the first start, the app MUST copy them there. It MUST NOT change a file that is already there, and MUST NOT write into its own bundle.

#### Scenario: New user
- **GIVEN** no `~/Documents/six`
- **WHEN** the app starts
- **THEN** the folder holds the examples, and files the user saves in the shell appear there

#### Scenario: Folder in use
- **GIVEN** a `~/Documents/six/hello.c` of the user's own before the first start
- **WHEN** the app starts
- **THEN** that file is unchanged and the missing examples are added

### Requirement: A new version keeps the user's files
At the first start of another version, the app MUST replace the examples the user has not changed and add new ones. It MUST NOT change files the user edited or made, and MUST NOT bring back files the user deleted while the folder remains.

#### Scenario: Edited example
- **GIVEN** the user edited `/bin/date.asm`, and the new version has another one
- **WHEN** the new version starts
- **THEN** the user's `date.asm` is unchanged, and `date` runs the user's version

#### Scenario: Untouched example
- **GIVEN** the user never changed `/bin/vi.asm`, and the new version has another one
- **WHEN** the new version starts
- **THEN** `vi` is the new one

#### Scenario: Deleted example
- **GIVEN** the user deleted `/lorem.asm`
- **WHEN** the new version starts
- **THEN** `/lorem.asm` is still gone

#### Scenario: Deleted folder
- **GIVEN** the user deleted all of `~/Documents/six`
- **WHEN** the app starts
- **THEN** the examples are copied as at the first start

### Requirement: Problems at the start are shown
If the app cannot start, for example because macOS denies it the Documents folder, it MUST show a dialog that says what failed, and then end with an error.

#### Scenario: No access to Documents
- **WHEN** the user denies the app access to Documents
- **THEN** a dialog names `~/Documents/six` and the place in System Settings that allows it

### Requirement: The app is signed
The app MUST carry a valid signature: ad hoc by default, or of the Developer ID that the caller of `make dmg` names. With a notary profile also named, the disk image MUST be notarized and stapled. No credential may be stored in the repository or printed.

#### Scenario: Default
- **WHEN** `make dmg` runs without a Developer ID
- **THEN** `codesign --verify --deep --strict` accepts the app, and the command says that macOS will block a downloaded copy until it is allowed

#### Scenario: Notary profile without a Developer ID
- **WHEN** only a notary profile is named
- **THEN** `make dmg` fails before building and says that a Developer ID is needed

### Requirement: The licenses come along
The app MUST hold the license of `six`, `NOTICE`, and the license texts of everything outside that is part of it: the crates, Rust's library, the font and the cc65 runtime. `make dmg` MUST fail if a crate's text is missing.

#### Scenario: Crate without a text
- **WHEN** a crate in the program has no license text and none is recorded for it
- **THEN** `make dmg` fails and names the crate
