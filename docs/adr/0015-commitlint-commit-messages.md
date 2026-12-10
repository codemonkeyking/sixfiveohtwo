# 15. Lint commit messages with commitlint

Date: 2026-12-07

## Status

Superseded by ADR 0042

## Context

Subjects already follow a one-line imperative “why” shape, but nothing rejected a different message. gitlint was considered; the intended tool is commitlint on the existing Node toolchain.

## Decision

Add `@commitlint/cli` as a devDependency. A Husky `commit-msg` hook rejects a message that is only comments or whitespace (commitlint’s CLI skips empty files), then runs `commitlint --edit`. `commitlint.config.js` treats the entire first line as the subject (not Conventional Commits `type(scope): subject`). Rules: non-empty sentence-case subject, maximum 120 characters, trailing period allowed, body optional.

## Consequences

- `npm install` still runs Husky; `git commit` now also fails on a message that violates those rules.
- New commits should start with a verb (`Add`, `Split`, `Document`), not an opcode mnemonic.
- Pull-request checks stay the four commands in ADR 0006.
