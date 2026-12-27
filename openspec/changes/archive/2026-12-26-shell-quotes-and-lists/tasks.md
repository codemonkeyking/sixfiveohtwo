# Tasks

## 1. Room

- [x] 1.1 Add a test that Tab leaves `$B800`–`$BAFF` as it was, and extend `the_shell_of_bin_fits` to the third part; see the latter fail; move completion there; verify that the tests of Tab pass

## 2. Quotes

- [x] 2.1 Add tests for quotes in words, redirects, wildcards, variables, parameters, scripts and the queue; see them fail; build the pass and the codes; verify that they pass
- [x] 2.2 Add tests for `/bin` programs, `argv` from both compilers, and a source with a space built in the machine; see them fail; change the programs and libraries; verify that they pass

## 3. Lists

- [x] 3.1 Add tests for `&&`, `||` and `;`, with errors, scripts, `exit`, the queue, Ctrl+C and programs that use `$C800`; see them fail; build them; verify that they pass

## 4. Documents and integration

- [x] 4.1 Add scenarios to `features/os-shell.feature` and verify that they pass
- [x] 4.2 Write ADR 0156; update the indexes, `docs/os.md`, `docs/memory-map.md`, the backlog and the slides
- [x] 4.3 Run all gates and `openspec validate`; verify that both pass
