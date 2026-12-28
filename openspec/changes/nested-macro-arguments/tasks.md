# Tasks

## 1. The fix

- [x] 1.1 Scenarios for the four cases of the spec in `features/mini-c-preprocessor.feature`; `FEATURES=preprocessor make bdd-features` shows them fail, for lost text and `unterminated macro call`
- [x] 1.2 The change of `callmacro()` in `examples/bin/cpp.c`, then `make tools`; the scenarios pass, and `git status` shows which images changed: `examples/bin/cpp` alone is expected

## 2. The workaround

- [x] 2.1 `quarry_test.c` uses `SPOT()` instead of `line()`, and `pit[SPOT(y) + x]` instead of `in()`; `make tdd T=test/quarry_test.c` passes with its 18 tests

## 3. Integration

- [x] 3.1 `make check` passes
