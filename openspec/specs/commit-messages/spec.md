# commit-messages Specification

## Purpose

A commit is rejected locally when its subject does not follow the project’s one-line imperative pattern.

## Requirements

### Requirement: A commit-msg hook runs commitlint
Creating a commit MUST run commitlint on the commit message. commitlint MUST be the project’s `@commitlint/cli` devDependency. A message that violates the project rules MUST reject the commit. A message that follows the rules MUST allow the commit if other hooks pass.

#### Scenario: Subject matches the pattern
- **WHEN** a developer commits with subject `Add relative JMP so deposited programs can jump.`
- **THEN** commitlint accepts the message

#### Scenario: Empty subject
- **WHEN** a developer commits with an empty subject
- **THEN** commitlint rejects the commit

### Requirement: Rules match existing history
commitlint rules MUST require a non-empty subject that starts with a capital letter, MUST allow a trailing period, MUST allow subjects up to 120 characters, MUST treat a body as optional, and MUST NOT require a Conventional Commits type prefix.

#### Scenario: Why-focused subject with a period
- **WHEN** the subject is `Split opcode handlers into cpu/ modules so instruction families can grow without enlarging decode and execute.`
- **THEN** commitlint accepts the message

#### Scenario: Conventional Commits prefix is not required
- **WHEN** the subject is `Add NOP as a one-byte pad.`
- **THEN** commitlint accepts the message even though it has no `feat:` prefix
