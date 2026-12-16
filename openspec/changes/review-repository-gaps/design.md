## Decisions

- **Report in the repo, not an artifact.** `docs/review/repository-review.md` is versioned with the code, and later fix changes can cite finding ids (`R-01`, ...).
- **Method.** Per area: read source and its tests together; run `go test -coverprofile` per package and read uncovered lines and branches of covered statements; diff each ROM entry point against its spec and ADR; probe wrap and bank edges ($FFFF, $0000, bank switches, stack page) by reading code.
- **Severity order:** wrong results or data loss, then crashes and unchecked errors, then spec/ADR mismatch, then coverage gaps, then nits.
- **Reproductions are skipped, not red.** AGENTS.md requires green `make test`; a skipped test with the finding id pins the defect until its fix change removes the skip.
- **Machine limits.** `go65` opens a Fyne window and cannot be driven from the terminal, so firmware behavior is judged from the `.asm` sources and existing Go tests (`rom/firmware_test.go`); anything needing a running machine becomes a proposed test, not a claim.

## Risks

- Findings may be numerous; the report ranks them and fixes are batched into separate changes rather than done here.
- A reading-only review can misjudge ROM behavior; such findings are marked "unverified" until a test reproduces them.
