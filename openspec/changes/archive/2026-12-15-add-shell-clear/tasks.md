## 1. Built-in

- [x] 1.1 In `rom/shell.asm`, add `"clear"` to the name table, `b_clear` to `btab`, and `clear` to the header comment.
- [x] 1.2 Write `b_clear`: return to `prompt` without clearing when `$D0A0` bit 7 is set, else `JSR KCLS` and `JMP prompt`; check that the prompt lands on row 0 with no blank row.
- [x] 1.3 Tests next to the shell tests (`rom/firmware_test.go`): clear after output, redirected clear, and `clear` in a pipe stage.

- [x] 1.4 Reset palette slots 0 and 15 and make the next prompt white on black; tests for both and for redirected clear leaving the palette.

## 2. Docs and checks

- [x] 2.1 Godog scenario in `features/` for both spec scenarios.
- [x] 2.2 Update deck slides `os` and `next`.
- [x] 2.3 Run `make test`, `make lint`, `make bdd`.
