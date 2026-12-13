# 56. Per-job Go caches in CI, seeded from main

Date: 2026-12-13

## Status

Accepted

## Context

After ADR 0055, `go-unit-tests` took about 3.5 minutes and `go-lint` about 4.5. Nearly all of it was cgo compiling GLFW and the go-gl bindings for `cmd/go65` (2m43s of `make test`; the tests themselves run in seconds), plus about 90 seconds building golangci-lint from source.

`actions/setup-go` caches by default, but it uses one key, derived from `go.sum`, for every job. `godog` finishes first and saves a cache without the Fyne/GL builds; the other jobs restore it, log a primary-key hit, and skip saving. GitHub also scopes caches by ref: a pull request restores only caches saved on its own ref or on its base branch, and the workflow never ran on `main`.

## Decision

- Turn off setup-go's cache and use `actions/cache` with a key that includes the job name, the Go version and the `go.sum` hash, so each job keeps the builds it needs.
- Cache the golangci-lint binary built into `.bin/` (keyed by linter version and Go version) and the golangci-lint analysis cache; build the linter only on a miss.
- Run the workflow on pushes to `main` as well as on pull requests, so `main` holds caches every pull request can restore and direct commits to `main` are checked.

## Consequences

- Warm runs skip the cgo and golangci-lint builds; a `go.sum` change or a new Go or linter version starts cold once.
- Because the key is fixed for a given `go.sum`, a saved build cache is not refreshed when only project code changes. Project packages are cheap to rebuild; dependency builds are the cost this targets.
- Three caches per ref count against the repository's 10 GB cache limit; GitHub evicts the least recently used.
