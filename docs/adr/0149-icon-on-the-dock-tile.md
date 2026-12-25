# 149. An icon drawn by code, on a view in the Dock tile

Date: 2026-12-25

## Status

Accepted. Extends ADR 0140.

## Context

macOS shows the generic `exec` picture in the Dock for a program that is not in an app bundle, and `winit` 0.30.13 sets an icon only on X11 and Windows. AppKit replaces the icon of an application with `setApplicationIconImage`, which is an `unsafe fn` in the `objc2-app-kit` that `winit` uses (0.2.2) and in 0.3.2. The workspace forbids `unsafe`.

## Decision

- **The Dock tile gets a view that shows the picture**, through `objc2-app-kit` 0.3.2, whose calls for this are safe. It is pinned exactly and built for macOS only. Rejected: `setApplicationIconImage`, which would end the ban on `unsafe` for one call; a crate that wraps it, which only hides the `unsafe`; an app bundle, as `cargo run` and `make run` start a bare program. An installer can still make a bundle.
- **The icon is drawn by code**, `crates/window/src/icon.rs`, for the size that is asked for: a glowing `65` over the horizon and grid of the startup screen. Below 64 pixels it has no grid. There is no image file to keep, and the digits are strokes of our own, not a font. The Dock gets 512 pixels with a margin of a tenth on each side, as a PNG in memory; X11 gets 128 without a margin.
- **It is set when the event loop resumes**, so a run without a window has no tile. A failure is ignored.

## Consequences

- The owner of the project saw the icon in the Dock. A headless run was checked to be unknown to the window server, so it has no tile.
- The view belongs to the tile only, so Cmd+Tab may still show the generic picture. That has not been checked.
- The generic picture can be seen for a moment at the start.
- On Wayland a program cannot set its icon, so nothing changes there. The icon has not been tried on X11; a test checks that `winit` takes it.
- CI runs on Linux and does not compile the macOS part, `crates/window/src/dock.rs`.
