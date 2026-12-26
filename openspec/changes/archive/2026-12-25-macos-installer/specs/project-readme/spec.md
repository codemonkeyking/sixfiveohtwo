# Spec Delta

## ADDED Requirements

### Requirement: README says how to install the app
The README MUST say how to install the macOS app from its disk image, how to allow it at the first start, where its files are, and that `make dmg` builds it.

#### Scenario: Blocked at the first start
- **WHEN** a reader's Mac blocks the downloaded app
- **THEN** the README names the steps in System Settings that open it

### Requirement: README says how to uninstall the app
The README MUST say how to remove the macOS app and what it keeps outside of itself, and that the folder in Documents holds the user's own files.

#### Scenario: Keep the files
- **WHEN** a reader wants to remove the app and keep what they made
- **THEN** the README tells them which folder to leave
