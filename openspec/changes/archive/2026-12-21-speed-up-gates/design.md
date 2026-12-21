# Design

## Context

See proposal.md for motivation. The current structure:

- **`make test`** runs 13 package specs sequentially, each with its own `go test -coverpkg -coverprofile` invocation. The packages are independent but the shell loop serializes them.
- **`make lint`** runs `gofmt -l`, `go vet ./...`, and `golangci-lint run` sequentially.
- **`make bdd`** runs `go test ./features -run TestFeatures`. The Godog suite creates a fresh `computer.New()` before every scenario (220+ scenarios). Each `computer.New()` reads four embedded `.asm` sources and calls `assemble.Assemble` four times (~5 400 lines total). The assembler is pure Go with no caching.
- The pre-commit hook (`scripts/gates.sh`) already skips irrelevant gates per ADR 0080, but the gates it does run execute sequentially via `make`.
- CI (ADR 0081) already skips irrelevant jobs, but each job's internal work has the same serial structure.

## Goals / Non-Goals

**Goals:**
- Cut local `make check` wall time by at least 50% on a code change.
- Keep the same correctness guarantees: 90% statement coverage, all features pass, lint clean.
- Record the changes in an ADR.

**Non-Goals:**
- Changing which scenarios exist or what they test.
- Restructuring CI jobs (the jobs are already path-gated; the wins are inside each job).
- Prebuilt ROM images (backlog item 13); the cache here is a test-time optimization, not a shipped binary.

## Decisions

### 1. Cache assembled ROM in `computer.New()` with `sync.Once`

**Choice:** Add a package-level `sync.Once` in `internal/computer` that assembles the four ROM sources into a 64 KiB snapshot on first call. `New()` copies the snapshot into the new CPU's memory instead of re-assembling.

**Why over alternatives:**
- *Prebuilt binary image (embed a `.bin`)*: couples the build to ROM layout, blocks backlog item 13, and adds a build step. The `sync.Once` is invisible to the rest of the code.
- *Per-test `TestMain` setup*: would help only the features package; the `sync.Once` helps every caller of `New()`, including unit tests in `internal/computer` and `internal/monitor`.

**Shape:** A `var romOnce sync.Once` and a `var romSnapshot [65536]byte` at package level. The once-func assembles kernal, monitor, shell, and monext into a temporary `cpu.New()`, copies its memory into `romSnapshot`, and records the palette and font bytes. `New()` calls `romOnce.Do(…)`, copies `romSnapshot` into the new CPU, and applies palette and font. The existing `var kernalSource`, `monitorSource`, etc. stay so tests can override them (e.g. `new_error_test.go`).

### 2. Parallel unit-test packages in `make test`

**Choice:** Replace the sequential shell loop with `go test` on all 13 packages at once, using `-coverprofile` per package and `-parallel` or multiple `-coverpkg` arguments. Go's test runner already parallelizes packages by default when given multiple paths.

**Shape:** A single `go test ./internal/cpu/... ./internal/computer ./internal/assemble ./internal/load ./internal/display ./internal/clock ./internal/keyboard ./internal/osfs ./internal/cc ./internal/text ./internal/video ./internal/monitor ./cmd/go65 -coverprofile=...` invocation, followed by the Python coverage checker on the merged profile. The `-coverpkg` flag can list the union of all package paths. If the single-profile approach loses per-package floor checks, fall back to GNU `parallel` or background jobs with `wait`.

**Why over alternatives:**
- *GNU parallel*: adds a dependency. `go test` already does this natively.
- *Keep sequential, only cache ROM*: the ROM cache saves BDD and computer/monitor tests but not the pure CPU, assemble, or cc packages. Parallelism helps them all.

### 3. `make lint` stays sequential

Running `gofmt`, `go vet`, and `golangci-lint` together was slower from a cold cache (28 s against 21 s) and no faster warm.

### 4. Godog scenarios run in parallel processes

**Choice:** `make bdd` compiles the features test binary and runs one copy per CPU. Each copy claims a scenario with an `O_EXCL` file in a shared directory and skips the rest.

**Why:** It keeps every scenario in the local gate. Goroutine concurrency is out because steps call `os.Chdir`; tagging slow scenarios `@slow` would leave only CI to check them.

### 5. ADR for gate-speed changes

**Choice:** A new ADR (next number after the current last, 0101) documenting what changed in the gates: the ROM cache, parallel packages, and parallel Godog processes. It follows the existing shape.

### 6. Findings from implementation

Measured on a 10-core Mac, uncached tests.

| Gate | Before | After |
| --- | --- | --- |
| `make test` | 157 s | 19 s |
| `make lint`, warm | 1.4 s | unchanged |
| `make lint`, cold, parallel tried | 21 s | 28 s (rejected) |
| `make bdd` | 136 s | 126 s |

- Coverage mode `atomic` took `internal/computer` from 16 s to 143 s (counters in the memory-manager byte loops). `set` costs about 2 s and reports the same percentages; no test uses `t.Parallel`.
- `computer.New()` cost 10.6 ms, about 3 s of BDD, so decision 1 is a small win, not the dominant one. BDD time is emulated mini-C and assembler builds: 8 of 273 scenarios take 82 s, the longest 42 s.
- With decision 4, `make bdd` takes 50 s on 10 processes and 53 s on 4.

## Risks / Trade-offs

- **ROM cache correctness** → The snapshot must include everything `New()` does after assembly (palette, font, `attachMapper`). `attachMapper` sets the store hook, which is per-instance and cannot be cached. The copy must be followed by `attachMapper()` on the new instance. Mitigation: a test that compares a cached `New()` machine's memory to a fresh assembly byte-for-byte.
- **Test isolation with shared ROM** → The ROM region is read-only at runtime (the store hook rejects writes above `$D100`). Sharing the snapshot is safe because no test mutates ROM. Mitigation: the existing store-hook tests confirm writes to ROM are rejected.
- **Coverage profile merging** → A single `go test` invocation with multiple packages writes one profile. The per-package 90% floor check currently runs per-package. The merged profile may hide a package below 90% if others compensate. Mitigation: keep per-package coverage checks by either running `go test` per package but in parallel (background jobs), or post-processing the merged profile by package.
- **`new_error_test.go` overrides `kernalSource`** → This test replaces the package-level source vars to inject errors. The `sync.Once` must not run before the test overrides. Mitigation: the once-func uses the source vars, not hardcoded calls; the test sets them before the first `New()`. Alternatively, the test can reset the `sync.Once` via an internal test helper.
