# Tasks

## 1. Processor

- [x] 1.1 Add decimal ADC and SBC in `internal/cpu/opcode/helpers.go`. Verify `TestDecimalADCVectors`, `TestDecimalSBCVectors`, and `TestDecimalMatchesReferenceForEveryInput`.
- [x] 1.2 Keep binary arithmetic when D is clear. Verify `TestDecimalClearKeepsBinary` and existing ADC/SBC tests.

## 2. Behavior and docs

- [x] 2.1 Add `features/decimal-mode.feature` and the flag step. Verify `make bdd`.
- [x] 2.2 Add ADR 0057 to `docs/adr/README.md` and AGENTS.md; update README. Sync `add-subtract` and `status-flags` specs.

## 3. Integration

- [x] 3.1 Run `make test`, `make lint`, and `make bdd`.
