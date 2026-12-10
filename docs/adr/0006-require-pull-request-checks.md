# 6. Require pull-request checks, and lint with JSLint

Date: 2026-12-06

## Status

Superseded by ADR 0042

## Context

The simulator has unit tests and Cucumber scenarios, and a pull request can merge without either of them running. It also has no linter and no dependency audit.

## Decision

Every pull request into `main` must pass four commands:

- `npm test`
- `npm run test:bdd`
- `npm run lint`
- `npm run audit`

`npm run lint` runs JSLint (`@jslint-org/jslint`). `npm run audit` runs `npm audit` with no severity cutoff and no ignore file. A failing command fails its GitHub check. A ruleset that would block the merge is deferred: GitHub returned HTTP 403 for this private repository and asked for GitHub Pro or a public repo.

## Consequences

- The unscoped `jslint` package is not the linter. Its bundled edition rejects ES modules.
- Source that JSLint rejects is adjusted without changing processor behavior, or the lint directive records an option the language needs.
- A vulnerability with no fixed release stops the audit instead of being waived.
