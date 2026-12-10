## 1. Node assembler GO

- [x] 1.1 Parse `GO` and `GO <addr>` in `assemble.js` (no bytes, last GO wins). After successful writes, `callFromMemory` from the operand, else last origin, else `$0C00`. Import `cpu.js` only. Verify the four assembler spec scenarios in `test/assemble.test.js` (`npm test`).

## 2. Go assembler GO

- [x] 2.1 Match that directive and post-encode `CallFromMemory` in `internal/assemble`. Verify the same four cases in `*_test.go` (`make test-go`).

## 3. Docs

- [x] 3.1 Add ADR 0041 (assembler may GO after encode; no monitor import). List it in `docs/adr/README.md` and `AGENTS.md`. Name `GO` in the README assembler layout if the layout mentions assemble. Verify `make lint-go` and `npm run lint`.
