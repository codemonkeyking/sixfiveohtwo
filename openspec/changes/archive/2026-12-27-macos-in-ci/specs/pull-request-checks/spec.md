# Spec Delta

## ADDED Requirements

### Requirement: The app builds on macOS
The check `macos` MUST run on Apple silicon whenever `lint` runs, and MUST pass only when clippy reports nothing for the whole workspace there, the tests of the app's contents pass, and `make dmg` builds the disk image.

#### Scenario: Code that only macOS compiles
- **WHEN** a pull request breaks `crates/window/src/dock.rs`
- **THEN** the check `macos` fails

### Requirement: Actions are pinned
The workflow MUST name every action by the hash of a commit.

#### Scenario: A moved tag
- **WHEN** the owner of an action moves its tag
- **THEN** the checks still run the commit they ran before

## MODIFIED Requirements

### Requirement: Failing checks block the merge
The ruleset of `main` MUST require `test`, `lint` and `bdd`, by their names in the workflow, and MAY require `macos`. A skipped check MUST NOT block.

#### Scenario: One check fails
- **WHEN** a required check fails
- **THEN** GitHub does not offer the merge without an override
