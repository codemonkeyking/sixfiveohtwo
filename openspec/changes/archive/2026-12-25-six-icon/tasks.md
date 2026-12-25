# Tasks

## 1. The drawing

- [x] 1.1 Add tests in `crates/window/tests/icon.rs` for the transparent corners, the colors and arrangement at 512 pixels, no grid at 32, the margin, and the sizes 16 and 1024; see them fail
- [x] 1.2 Draw the icon in `crates/window/src/icon.rs`; verify that the tests pass
- [x] 1.3 Write it as PNG at 512, 128 and 32 pixels to the scratchpad, look at each, and show them to the user before going on

## 2. The window

- [x] 2.1 Add a test that `winit` accepts the 128-pixel icon, see it fail, and then give the icon to the window attributes; verify that the test passes
- [x] 2.2 Pin `objc2-app-kit`, `objc2`, `objc2-foundation` and `png` for macOS only, and set the Dock tile when the event loop resumes; verify that `make lint` passes with `unsafe_code = "forbid"` unchanged
- [x] 2.3 On macOS, open `six -root examples` and look at the Dock and at Cmd+Tab, and run `six -headless examples/hello.asm` and see no tile; note both results for the ADR

## 3. Records

- [x] 3.1 Write ADR 0149 with what 2.3 showed, and add it to `docs/adr/README.md` and the list in `AGENTS.md`; verify that the links resolve
- [x] 3.2 Add the new package to `NOTICE` and the icon to the README; verify the license against the package
- [x] 3.3 Update the deck slides `glance` (ADR count) and `next`, and republish those files; verify the live version

## 4. Integration

- [x] 4.1 Run `make check` and `openspec validate six-icon --strict`; both pass
