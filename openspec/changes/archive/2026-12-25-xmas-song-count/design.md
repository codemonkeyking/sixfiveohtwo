# Design

## Context

The cars change when the train leaves the page near the end of the next-to-last song (ADR 0147). One song has no such song before it.

## Goals / Non-Goals

**Goals:** any number from 1 to 20, both trains for one song, the show without `-n` as it was.

**Non-Goals:** choosing which songs, repeating a song to fill the time.

## Decisions

- **With one song the countdown is over as it starts,** so the next round is Santa's and no flight begins.
- **The end of the last song and the fall of the curtain are two steps.** With one song the curtain waits until the train wraps, where it is parked off the page. With more it falls at once, as before, since the cars change early enough (ADR 0147).

## Risks / Trade-offs

- [After a short song the train drives on in silence, 8 to 16 seconds with the recording] → As asked.
