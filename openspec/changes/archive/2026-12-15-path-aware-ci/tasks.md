# Tasks

## 1. Classifier

- [x] 1.1 Add explicit `scripts/*` and `.github/*` rules to `classify` in `scripts/gates.sh` that run all three gates, and extend `scripts/gates_test.go` for them.

## 2. Workflow

- [x] 2.1 Add a `changes` job to `.github/workflows/pull-request-checks.yml`: `fetch-depth: 0`, diff against the base, run `scripts/gates.sh --classify`, output `test`, `lint`, `bdd`; on push to `main` or any failure output all true.
- [x] 2.2 Add `needs: changes` and the job-level `if` to `go-unit-tests`, `go-lint`, and `godog`.

## 3. Records

- [x] 3.1 Write `docs/adr/0081-path-aware-ci.md` and add it to `docs/adr/README.md` and the AGENTS.md ADR list; update the "CI is not changed here" note in ADR 0080 only by reference from the new ADR.
- [x] 3.2 Remove item 7 from `docs/backlog.md`.

## 4. Verify

- [x] 4.1 Run `make test`, `make lint`, and `make bdd`.
- [ ] 4.2 With the user's approval, open draft example pull requests (docs-only, Go-only, workflow change), confirm which jobs run, and link them in the ADR.
