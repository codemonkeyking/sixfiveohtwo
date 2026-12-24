# 132. xmas loads its scene from a file

Date: 2026-12-23

## Status

Accepted

## Context

`xmas` drew its scene behind the closed curtain each time it ran. The boughs and the mountains choose a color for every pixel, which took 4.6 seconds from cc65 and 16.5 from `mcc`, whose build a window session runs. The hem of the curtain took another 0.6 or 1.5 seconds before anything was shown.

## Decision

- **`/lib/xmas/scene.c` draws the scene and writes it to `/lib/xmas/scene`,** 75,808 bytes: the hem, the page and the 16 pictures of the driver rods, as they lie in the banks. Both are in the repository, and a test runs the program from both compilers and compares.
- **`xmas` reads the file into the banks** in blocks of 256 bytes, through the room its songs use later. The colors, the sprites and all that moves are still its own work.
- **`scene.h` has what the two programs share:** where things are, the palette slots and the sprites.
- **No compression.** The reads take a fraction of a second, and the file is an eighth of the recording's.
- **Without the file there is no show.** `xmas` says that it cannot read the scene and ends.

Rejected: faster drawing code. The mountains and boughs have about 20,000 pixels to choose, at some hundred cycles each in `mcc`'s code; and lifting the curtain on a scene that is still being drawn.

## Consequences

- The curtain shows after 0.04 seconds from cc65 and 0.15 from `mcc`, and the scene is ready after 0.4 and 1.5 seconds, where it was 5.2 and 18. The page is the same to the pixel.
- A change to the scene needs `./lib/xmas/scene.c` in the shell afterwards. The test fails until then.
- The drawing code was most of what [ADR 0131](0131-page-some-functions.md) paged in `xmas`. What is left of the opening and the curtain still is.
- Loading a segment stores its file handle in the file device's register. A program that reads with the port itself, as `xmas` does, has to store its own handle again after a call that may be paged.
