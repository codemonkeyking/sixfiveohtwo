# 69. A bank-to-bank copy and BCOPY

Date: 2026-12-14

## Status

Accepted

## Context

ADR 0067 gave the machine two hires pages in aux banks 2 and 3, but nothing could move one onto the other. The memory manager moves bytes between main memory and a bank, and inside one bank, and a 64,000-byte page cannot pass through the free part of main RAM. `orbits.asm` therefore redrew everything every frame: BCLS, the Sun, the planets, and Voyager's whole trail from a point list of up to 1,024 entries. The trail loop made late frames cost about twice the early ones, so one Earth year drifted away from a minute.

## Decision

- **A copy command in the memory manager.** `MMCOPY` (`$04`) copies `MMLEN` bytes from bank `MMBANK` at `MMOFF` to bank `MMDBANK` at `MMDST`. `MMDBANK` is a new register at `$D08B`, so the manager's range is `$D080`–`$D08B`. The host runs it at once with no added cycles. Same-bank copy behaves as move. A destination bank outside 1–3 is refused, and `MMCMD` reads `$FF`.
- **A kernal entry `BCOPY` at `$FFF0`.** It copies the hires bank `BANKSEL` names (2 or 3) over the other hires bank in one command. With `BANKSEL` 3 that puts hires page 2 on page 1; with 2 it saves page 1 to page 2. Any other `BANKSEL` does nothing. It follows BCLS, HPLOT, and HLINE, which also take their bank from `BANKSEL`, and it never changes `RAMRD`, `RAMWRT`, `PAGE2`, or `BANKSEL`.
- **Orbits uses it as a back buffer.** Page 2 keeps the Sun and Voyager's trail, one new pixel a frame. Each frame copies page 2 over page 1 and draws the planets on top. The point list and the per-frame BCLS are gone, and a frame costs the same however long the trail grows.

## Consequences

- A program can keep static graphics on one page and draw moving ones on the other for the price of three instructions and a JSR.
- `MMCOPY` is general: any offset, length, and pair of banks, including the text bank. Only BCOPY is a kernal entry.
- Planets and other late-drawn bodies overwrite what BCOPY brought in, so a body sitting on the trail hides it. Orbits shows Voyager's head under a planet at the encounters.
- The first free kernal jump slot after PLOT was `$FFF0`. The slots `$FFF3` and `$FFF6` remain, and `$FFFA` begins the vectors.
- A program that runs under the OS and uses page 2 shares bank 3 with vi's text buffer, as before.
