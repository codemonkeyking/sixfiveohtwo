# 30. Kernal CLS and host terminal erase

Date: 2026-12-07

## Status

Accepted

## Context

SCROLL moves the 80×24 page in RAM. A demo that prints `formatTextPage` without erasing the host terminal stacks 24-line dumps, so the scroll is hard to see. Filling the page also needed a kernal home-and-blank, not only host `fillCells`.

## Decision

CLS at `$FFE7` fills glyphs with `$20` and color RAM with `$26`, then sets cursor `$24`/`$25` to 0. `clearTerminal` writes ANSI erase-and-home to a host stream. The scroll example BRKs between frames so the runner can erase the terminal and reprint the page.

## Consequences

- `$FFE7` is in `$F800`–`$FFEF`.
- The `*` monitor does not CLS the host terminal.
