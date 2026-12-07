# Design

## Context

`package.json` has `npm test` (`node --test`) and `npm run test:bdd` (`cucumber-js --format pretty`). There is no lint script, no audit script, and no `.github` workflow. The repo is on GitHub at `codemonkeyking/sixtyfiveohtwo`, with Node `26.14.0` pinned in `mise.toml`. See proposal.md for why the gate exists. The contract is `specs/pull-request-checks/spec.md`.

## Goals / Non-Goals

**Goals:**

- Four separately reported pull-request checks, each failing on a non-zero exit.
- Four checks that show up on a pull request. A ruleset that would block the merge is deferred: GitHub returned HTTP 403 for this private repository and asked for GitHub Pro or a public repo, and the maintainer declined that upgrade.
- One JSLint command and one audit command that a developer can run before opening the pull request.

**Non-Goals:**

- ESLint, Prettier, or a local git pre-commit hook.
- Changing opcodes, cycle costs, or Cucumber scenarios except where JSLint requires a behavior-preserving edit.
- Ignoring a vulnerability to make `npm audit` exit 0.

## Decisions

### Four jobs in one workflow

Add `.github/workflows/pull-request-checks.yml`, triggered on `pull_request` for `main`. Four jobs, so GitHub reports four checks:

| Job | Command |
| --- | --- |
| `unit-tests` | `npm test` |
| `behavior-tests` | `npm run test:bdd` |
| `jslint` | `npm run lint` |
| `dependency-audit` | `npm run audit` |

Each job checks out the pull request, installs Node `26.14.0`, runs `npm ci`, then its command. `npm ci` uses the lockfile, so the audit sees the same tree as the tests.

Alternative considered: one job with four steps. A later step would not run after an earlier failure, and GitHub would show one check instead of the four the spec names.

### JSLint is the linter

Add `@jslint-org/jslint` as a dev dependency and a `lint` script that runs it on the first-party JavaScript: `cpu.js`, `index.js`, `test/**/*.js`, and `features/**/*.js`. Do not lint `node_modules`. The unscoped `jslint` package is the 2018 edition and rejects `import` and `const`, so it cannot lint this ES module program.

The current sources use ES modules, method shorthand, `node:` imports, and a regular expression in the step definitions. Edit those files only as far as JSLint requires, then re-run `npm test` and `npm run test:bdd` to show the processor behavior is unchanged. Prefer a single JSLint option source (a config file the CLI reads, or one shared directive style) over a different option set per file.

Alternative considered: ESLint. The request names JSLint, and ESLint would be a second linter with its own config.

### Audit means a clean `npm audit`

Add `"audit": "npm audit"`. Do not pass `--audit-level` and do not add an ignore file. If `npm audit` fails on the current lockfile, upgrade the affected dependency to a fixed release and refresh `package-lock.json`. If no fixed release exists, stop and report it instead of waiving the advisory.

### The merge ruleset is deferred

`gh api` to create a repository ruleset returned HTTP 403: `Upgrade to GitHub Pro or make this repository public to enable this feature.` The maintainer chose to keep the repository private and not upgrade. The workflow still reports the four checks. No ruleset is created, and a failing check does not block the merge. Add the ruleset later if the repository becomes public or the account gains GitHub Pro.

### Record the tool choice

Add ADR 0006, Accepted, stating that pull requests use these four checks and that JSLint is the linter. Add the row to `docs/adr/README.md` and the current-record list in `AGENTS.md`.

## Risks / Trade-offs

- [JSLint rejects a construct the tests rely on] → Change the spelling, not the behavior, and prove it with the existing unit and behavior tests.
- [`npm audit` fails on `@cucumber/cucumber` or a transitive package with no fix] → Stop. Do not silence the advisory.
- [The GitHub token cannot create a ruleset] → Accepted for this repository. The workflow reports the checks, and the ruleset waits until GitHub allows it without a paid plan.
- [Node in Actions drifts from `mise.toml`] → The workflow pins `26.14.0`, the same version as `mise.toml`. Changing either pin updates the other in the same change.

## Migration Plan

No data migration. The next pull request into `main` runs the four checks. Merging is still allowed when a check fails, until a ruleset can be created.
