# 181. Track in rails has one owner, and others pay to use it

Date: 2026-12-27

## Status

Accepted

## Context

[ADR 0168](0168-a-railroad-game.md) let railroads share the pieces of track that touch a city, or three rivals could shut Boston off. Shared pieces were drawn on top of each other, so the map showed the last owner only. The crayon rail games have one owner for each piece. The coast has cities with only three sides on land, so four railroads cannot all have a piece there.

## Decision

- **A piece of track has one owner**, everywhere. This replaces "Track that touches a city can be shared" of ADR 0168.
- **Cities keep sides free.** Who has track at a city may lay more there only while a piece stays free for each railroad that has none, and nobody takes the last free piece of a railroad's home. A piece between two cities does not count and is always allowed. A railroad that has nothing at a city may take any free piece but that one, or in a first version the railroad of Boston could not start.
- **An engine may run over the track of others for a dollar a piece**, which the owner gets, also when that leaves a debt. So a city whose sides are all taken can still be reached. Rejected: a limit on the railroads at a small city, which shuts off the last one.
- **The search has a fourth kind, `TO_REACH`**: new track, but over that of others where it is there. A piece of another counts 2, as it is paid for at each run, so own track is preferred. Computers look with it. A person points at a place and gets new track only, because the price in the question is that of track.
- **The marks of the cities are bits in `toll[]`**, which the search reads anyway, worked out before each search.

## Consequences

- The map shows who owns each piece.
- A railroad can earn from a line that others need.
- Joining a big city still takes track of one's own.
