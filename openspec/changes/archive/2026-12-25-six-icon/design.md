# Design

## Context

- `winit` 0.30.13 sets a window icon on X11 and Windows. On macOS and Wayland it ignores it.
- The workspace has `unsafe_code = "forbid"`, which no crate can relax locally.
- `NSApplication::setApplicationIconImage` is an `unsafe fn` in `objc2-app-kit` 0.2.2 (which `winit` uses) and in 0.3.2. In 0.3.2, `dockTile`, `setContentView`, `display` and `NSImageView::imageViewWithImage` are safe. A trial build with `forbid` compiled; the result in the Dock has not been seen yet.
- `cpal` already brings `objc2` 0.6.5 and `objc2-foundation` 0.3.2.
- CI runs on Linux only.

## Goals / Non-Goals

**Goals:** one drawing for every place and size, no `unsafe`.

**Non-Goals:** an app bundle, an `.icns` file, a `.desktop` file for Wayland, an icon that changes with the program.

## Decisions

- **The Dock tile gets a view with the picture**, through `objc2-app-kit` 0.3.2, pinned exactly and for macOS only. Rejected: `setApplicationIconImage`, as it would end the ban on `unsafe` for one call; an app bundle, as `cargo run` and `make run` start a bare program (the installer in the backlog can add one); a crate that wraps the call, as it only hides the `unsafe` and adds more code from others.
- **The icon is drawn by code**, in `crates/window/src/icon.rs`: a function from a size to RGBA pixels, with edges smoothed by their distance. It needs no image file or drawing tool, is tested on Linux, and can be exported for an installer later. The digits are bars, as in `splash.asm`, so no font outline is used. Rejected: a PNG in the repository, which needs a source and a decoder; a frame of `splash`, whose title cannot be read at 32 pixels.
- **`65`, not the full name**, as two characters stay readable in a task bar.
- **The tile fills about 80% of the square on macOS**, as other Dock icons do, and all of it on X11. The margin is an argument of the drawing.
- **It is set when the event loop resumes**, on the main thread, just before the window is made. Headless runs never get there.
- **AppKit gets a PNG in memory**, encoded with the `png` crate that `crates/six` pins. The tile is 512 pixels, X11 gets 128.
- **Failures are ignored**, as an icon is no reason to stop.

## Risks / Trade-offs

- [The view belongs to the Dock tile, so Cmd+Tab may still show `exec`] → Look at it by hand and record the result in ADR 0149. The spec promises only the Dock.
- [The generic picture may flash before the loop starts] → Accepted; only a bundle avoids it.
- [CI does not compile the macOS part] → It is a few lines, checked by `make check` on macOS and by hand. The drawing is tested everywhere.
- [X11 cannot be tried here] → `winit` does the work. The test checks that it accepts the pixels, and the ADR says that no X11 window was tried.
