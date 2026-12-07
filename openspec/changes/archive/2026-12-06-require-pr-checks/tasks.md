# Tasks

## 1. Local checks

- [x] 1.1 Add the `jslint` dev dependency and an `npm run lint` script that lints `cpu.js`, `index.js`, `test/**/*.js`, and `features/**/*.js`. Change those sources only as JSLint requires. Verify `npm run lint` exits 0, and that `npm test` and `npm run test:bdd` still pass.

- [x] 1.2 Add an `audit` script that runs `npm audit` with no audit level and no ignore file. If the current lockfile reports a vulnerability, upgrade the affected dependency to a fixed release and refresh `package-lock.json`. Verify `npm run audit` exits 0. If no fixed release exists, stop and report the advisory instead of waiving it.

- [x] 1.3 Add ADR 0006, Accepted, for the four pull-request checks and the choice of JSLint. Add its row to `docs/adr/README.md` and to the current-record list in `AGENTS.md`. Verify the index lists 0006 as Accepted and the record names `npm test`, `npm run test:bdd`, `npm run lint`, and `npm run audit`.

## 2. Pull request workflow

- [x] 2.1 Add `.github/workflows/pull-request-checks.yml`, triggered on `pull_request` for `main`, with jobs `unit-tests`, `behavior-tests`, `jslint`, and `dependency-audit`. Each job installs Node `26.14.0`, runs `npm ci`, and then runs `npm test`, `npm run test:bdd`, `npm run lint`, or `npm run audit`. Verify the workflow file contains those four job names, that trigger, that Node version, and those commands.

## 3. Merge gate

- [x] 3.1 Leave the merge ruleset unset. GitHub returned HTTP 403 (`Upgrade to GitHub Pro or make this repository public to enable this feature.`), and the maintainer declined the upgrade. Verify ADR 0006 and the pull-request-checks spec say the four checks are reported and that no ruleset blocks the merge.
