# Tasks

## 1. Cycle table test

- [x] 1.1 Add `internal/cpu` table of 151 legal NMOS opcodes with masswerk base cycles and `*` / `**` flags. Verify a test that `Lookup` base `Cycles` matches every row.
- [x] 1.2 Execute LDA abs,X page-cross (5), BEQ taken across page (4), STA abs,X page-cross (5), ASL abs,X page-cross (7), BRK (7), JMP ($xxFF) (5). Verify those totals. If a row disagrees, change the opcode to masswerk NMOS.

## 2. Docs

- [x] 2.1 Add ADR 0048 pinning masswerk NMOS as the cycle source, update `docs/adr/README.md` and `AGENTS.md`. Verify those name https://www.masswerk.at/6502/6502_instruction_set.html.
- [x] 2.2 Add a README sentence that legal NMOS cycle costs follow that page, without pasting the catalog. Verify the README names masswerk.

## 3. Integration

- [x] 3.1 Run `make test`, `make lint`, and `make bdd` and verify they pass.
