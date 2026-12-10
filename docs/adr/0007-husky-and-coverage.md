# 7. Enforce local checks with Husky, and require unit-test coverage

Date: 2026-12-06

## Status

Superseded by ADR 0042

## Context

The four pull-request checks in ADR 0006 run on GitHub after a branch is pushed. A commit can still land locally with a failing test, a JSLint warning, a failing scenario, or a known vulnerability. Unit tests can also stay green while new processor code has no tests.

## Decision

Husky installs a `pre-commit` hook. The hook runs, in order:

- `npm test`
- `npm run lint`
- `npm run test:bdd`
- `npm run audit`

A failing command rejects the commit.

`npm test` uses the Node test runner's coverage report and fails below these floors, measured on `cpu.js` and `index.js`:

- 90% lines
- 80% branches
- 90% functions

The command-line bootstrap in `index.js` (the branch that calls `main` only when the file is the program) is the known gap under the branch floor.

## Consequences

- `npm install` runs `husky`, which sets `core.hooksPath` to `.husky/_`.
- The same `npm test` command is what the pull-request unit-test check runs, so the coverage floors apply there too.
- New source in `cpu.js` or `index.js` needs unit tests that keep the report above those floors.
