# Tasks

## 1. Starting as an app

- [x] 1.1 Add tests for the decision to start as an app (in a bundle without arguments, with arguments, outside a bundle, bundle without a root), see them fail, then implement it in `crates/six`; verify that they pass and that the existing launch tests are unchanged
- [x] 1.2 Add tests for each row of the design's table, a missing root, a symlink, an interrupted copy, an unchanged version, and a program whose source is kept or deleted; see them fail, then write the installing of the root; verify that they pass
- [x] 1.3 Add tests that a start error reaches the dialog with quotes and newlines intact and still ends with an error, see them fail, then show it with `osascript`; verify that they pass and that denied access names the folder and the setting

## 2. The contents of the app

- [x] 2.1 Create `crates/bundle` with a test that the tool images, `sh` and `splash` are made and the root boots without cc65 and with the include directory elsewhere; see it fail, implement, and verify that it passes
- [x] 2.2 Add a test that a source which does not build fails by name, see it fail, then build all programs in parallel; verify that every `.c` and `.asm` of the root, `bin` and `mcc` has an image and that `run` queues no stage for one
- [x] 2.3 Add a test for a crate without a license text, see it fail, then collect the texts and commit the missing ones and cc65's with their sources in `NOTICE`; verify that all crates of the program are covered
- [x] 2.4 Add a test for the names and sizes of the iconset, see it fail, then write it; verify that `iconutil` accepts it on macOS

## 3. The disk image

- [x] 3.1 Add tests in `crates/bundle/tests` that `scripts/dmg.sh` refuses a notary profile without a Developer ID and a system other than macOS, see them fail, then write the script and `make dmg`; verify that they pass and `make help` lists the target
- [x] 3.2 Run `make dmg`; verify with `codesign --verify --deep --strict`, `plutil -lint`, a mount that shows the app and Applications, and `otool` that only system libraries are linked and macOS 11 is the minimum
- [x] 3.3 With the user, install the app from the image marked as downloaded and open it: note what macOS asks, the icon in Finder, the Dock and Cmd+Tab, `snake`, the sound, `cc -o hi hello.c`, an edit to `date.asm`, a second version over an edited file, and denied access to Documents. Ask before moving an existing `~/Documents/six`

## 4. Records

- [x] 4.1 Write ADR 0150 with what 3.2 and 3.3 showed and that notarizing was not tried, and add it to `docs/adr/README.md` and `AGENTS.md`, with `crates/bundle` in its list of crates; verify that the links resolve
- [x] 4.2 Describe the app in the README and `docs/os.md`; verify the first-start steps against 3.3
- [x] 4.3 Update the deck slides `glance` (ADR count) and `next`, and republish those files; verify the live version

## 5. Integration

- [x] 5.1 Run `make check` and `openspec validate macos-installer --strict`; both pass
