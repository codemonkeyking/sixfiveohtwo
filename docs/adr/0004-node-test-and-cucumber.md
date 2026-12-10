# 4. Use node:test for units and Cucumber for behavior

Date: 2026-12-06

## Status

Superseded by ADR 0042

## Context

The package is a small native ES module on Node 26. Jest can test Node code, and it also brings its own runner and ESM configuration. The behaviors worth reading as specifications (an instruction, an addressing mode, a short program) are a different size of test from flag and wraparound cases.

## Decision

- Unit tests use `node:test` and `node:assert/strict`. They live in `test/**/*.test.js` and run with `npm test` (`node --test`).
- Behavior specifications use `@cucumber/cucumber`. Features live in `features/**/*.feature`. Step definitions live in `features/step_definitions/` and call the public API in `cpu.js`.
- The `test:bdd` script is added in the same change as the first feature, and it runs `cucumber-js`.
- Scenarios state observable processor behavior. Branch, parse, and "nothing changed" cases stay in the unit tests.

## Consequences

- The unit runner is already in the pinned Node version, so unit tests have no test-framework dependency.
- Cucumber is a dependency once the first feature arrives, and that feature is the reason to install it.
- A change to either runner needs a new ADR that supersedes this one.
