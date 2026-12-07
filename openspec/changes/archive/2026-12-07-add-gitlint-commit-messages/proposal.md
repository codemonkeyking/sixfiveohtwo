# Proposal

## Why

Commit subjects in this repo already share a voice (imperative, why-focused, one line) but nothing rejects a different shape. A Husky `commit-msg` hook with commitlint makes that pattern mechanical.

## What Changes

- Add `@commitlint/cli` as a devDependency. Record that choice in ADR 0015 (the Node toolchain stays mise; no Python gitlint).
- Add an ESM `commitlint.config.js` that matches current history: capitalized imperative subject, optional trailing period, max 120 characters, body optional. Do not use `@commitlint/config-conventional` (`feat:` / `fix:`).
- Add `.husky/commit-msg` so a non-conforming subject fails the commit.
- Mention the hook in `AGENTS.md`.
- Do not add a fifth GitHub pull-request check (ADR 0006 still names four).

## Capabilities

### New Capabilities
- `commit-messages`: local commitlint enforcement of the project’s commit-subject pattern

### Modified Capabilities

## Impact

- `package.json` / lockfile, `commitlint.config.js`, `.husky/commit-msg`
- `docs/adr/0015-*.md`, `docs/adr/README.md`, `AGENTS.md`
- Existing commits are not rewritten
