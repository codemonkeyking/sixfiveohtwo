# Proposal

## Why

Pull requests can merge without anyone running the unit tests, the Cucumber scenarios, a linter, or a dependency audit. The simulator now has those checks locally, and a pull request should fail when any of them fail.

## What Changes

- Run four required checks on every pull request: `npm test`, `npm run test:bdd`, JSLint, and `npm audit`. A non-zero exit fails that check.
- Add JSLint as the project's lint tool, with a script that lints the project's JavaScript, and adjust the current sources so that script passes.
- Make `npm audit` pass with no reported vulnerabilities.
- Expose the same four commands locally so a developer can run what the pull request runs.
- Record the choice of JSLint and the pull-request gate in an ADR.

## Capabilities

### New Capabilities

- `pull-request-checks`: A pull request runs the unit tests, the behavior scenarios, JSLint, and `npm audit`, and a failing command fails that check. A ruleset that blocks the merge is deferred.

### Modified Capabilities

- None. `instruction-cycles` and `zero-page-load-store` describe processor behavior, and this change does not alter those requirements.

## Impact

- A new GitHub Actions workflow on pull requests to `main`, using the Node version pinned in `mise.toml`.
- `package.json` scripts and a JSLint dev dependency. `cpu.js`, `index.js`, `test/cpu.test.js`, and `features/step_definitions/processor_steps.js` are the files JSLint must accept.
- `package-lock.json` if the audit or the new dependency changes it.
- `docs/adr/` for the new decision. No processor opcodes, cycle costs, or feature scenarios change.
