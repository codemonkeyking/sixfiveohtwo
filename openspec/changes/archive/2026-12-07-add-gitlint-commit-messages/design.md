# Design

## Context

See proposal.md Why. Toolchain is mise Node/npm (ADR 0001). Husky `pre-commit` already runs test/lint/BDD/audit (ADR 0007). Recent subjects are one imperative sentence with a trailing period, often longer than Conventional Commits’ 72-character header. The earlier gitlint/Python idea is replaced: the user wanted **commitlint**.

## Goals / Non-Goals

**Goals:**
- Reject empty, uncapitalized, or over-long subjects at `git commit`
- Keep accepting the current message style

**Non-Goals:**
- Rewriting git history
- `@commitlint/config-conventional`
- A fifth GitHub Actions check
- Python gitlint or a mise pipx tool

## Decisions

### `@commitlint/cli` as a devDependency

Same runtime as the rest of the repo. Alternative: gitlint via pipx — rejected; the intended tool is commitlint. Do not add `@commitlint/config-conventional`.

### Custom parser: whole first line is the subject

Default commitlint parsing expects `type(scope): subject`. This repo does not use that. `commitlint.config.js` (ESM) uses a `headerPattern` that captures the entire first line as `subject`, and turns off `type-empty` / `type-enum`.

Rules:
- `subject-empty`: never
- `header-max-length`: 120
- `subject-case`: sentence-case (matches `Add`, `Split`, `Document`)
- `subject-full-stop`: do not forbid `.` (history uses a closing period)
- body optional

### Husky `commit-msg`

`.husky/commit-msg`:

```sh
mise exec -- npx --no -- commitlint --edit "$1"
```

`pre-commit` stays unchanged.

### ADR 0015

New ADR: add `@commitlint/cli`; hook enforces the subject pattern. AGENTS.md: subjects are commitlint-checked.

## Risks / Trade-offs

- [sentence-case rejects `LDA` or `ADC` as the first word] → Start subjects with a verb (`Add`, `Fix`, `Split`), as existing commits already do.
- [Agents that skip hooks] → Same as today for pre-commit; do not document `--no-verify`.

## Migration Plan

`npm install -D @commitlint/cli`, add config and hook, pipe a sample subject through `commitlint`. Rollback is remove the dependency, config, and hook.

## Open Questions
