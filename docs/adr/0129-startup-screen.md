# 129. A startup screen that the host types into the shell

Date: 2026-12-23

## Status

Accepted

## Context

`go65 -root` opened its window on a bare prompt. A picture in the style of the status deck's first page should come first, drawn by the machine. The ROM has 102 free bytes in pieces of at most 15 and the shell has 3 ([ADR 0128](0128-shell-wildcards.md)), so neither can hold the picture or the code to start it. The shell empties its queue when it starts ([ADR 0106](0106-shell-queue-in-bank-1.md)).

## Decision

- **The screen is a program, `/bin/splash.asm`.** It works from any prompt and can be replaced or removed like any other.
- **The host types `splash` and Return** as the first keys of a session that has a window and a root with `/bin/splash` or `/bin/splash.asm`. `-nosplash` leaves it out. Headless runs, sessions without a window, the monitor without a root and `.asm` runs never have it, so scripts and tests see no change.
- **The host assembles `/bin/splash.asm` in native build mode too,** as it does `/bin/sh.asm`. Building it with `run` ([ADR 0100](0100-native-exec-build.md)) would delay the boot and print a line.
- **The letters are our own.** They are lists of filled rectangles that resemble the wide, square Orbitron of the deck. Taking pixels from the font would add an outside source and its license.
- **The glow is the same rectangles, grown** by 3 and by 1 pixel in darker colors, before the letters. The page is drawn while its 16 palette slots all hold the ground color, and fades in through the palette.
- **It cleans up after itself**: the 16 slots, the bitmap and the text page. SYSCLEAR would make the next prompt white.

## Consequences

- A window boot takes about 7 seconds more unless a key is pressed: 2 to draw and fade, 5 shown.
- The typed line can be seen for a moment before the picture.
- One key typed before the prompt is taken by the screen.
- A window session recorded with `-video` or limited with `-cycles` includes the screen; use `-nosplash`.
- No ROM, shell byte or memory-map range is used.
