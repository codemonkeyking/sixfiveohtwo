# Design

## Context

The train is one picture on hires page 2, which a rectangle copy puts on page 1 a column further left at each step. Off the left edge it starts again on the right. A round takes 612 columns at 30 a second, 20.4 seconds. The songs take 19.2 to 43.4 seconds, with 2.2 between them. The scene comes from a file (ADR 0132).

## Goals / Non-Goals

**Goals:** the change costs no tick, no main memory for pictures, and is never seen; the last train is always seen whole.

**Non-Goals:** another locomotive or caboose, cars that move by themselves.

## Decisions

- **Three pictures of 46×33 pixels in the scene file**, drawn by `scene.c` with the shapes it has and two small pictures of its own. They fit the 1,536 bytes left behind the hires page in banks 2 and 3 and the gap at `$7200` in bank 1. Three rectangle copies onto page 2 change the train, at the moment it wraps.
- **When:** at the first wrap with less than 9 seconds left of the next-to-last song, or after it. A wrap earlier than that is followed by another at least 10 seconds before the end of the last song, even the shortest. Rejected: at the first wrap in the last song, as with a short one the train may not come back in time; and a longer show, as silence would follow the last song.
- **The length of the next-to-last song is added up when it starts**, from its melody, and counts down with the ticks. No flight starts with less than 1,000 ticks left, as one takes 416.
- **Santa and the reindeer use the palette rows of the flying team**, which `xmas` sets anyway.

## Risks / Trade-offs

- [In 9 of about 20 seconds of chance the last train comes in while the next-to-last song ends] → It is still there for the whole last song.
