# 209. Retire the game of nations

Date: 2027-01-01

## Status

Accepted

## Context

`realms` ([ADR 0204](0204-a-game-of-nations.md)) was the first step of a game of nations, and the backlog had diplomacy and sieges as the next one. Since then `ages` ([ADR 0207](0207-a-game-of-cities-and-discoveries.md), [ADR 0208](0208-four-peoples-battles-and-roads.md)) has come, also a game of strategy on a map against rivals that the machine leads. The user decided on 2027-01-01 to retire `realms`.

## Decision

- **`realms` leaves the repository**, with its library, tests and feature, its entry in `NOTICE`, and the item in the backlog. The OpenSpec change `nations-game`, which was never archived, goes too, so its requirements do not become a main spec.
- **The records stay.** ADR 0204 and the archived changes that mention the game are history. Commit `40d7d90` has the game as it was added.
- **What `ages` took over stays.** It copied its ideas from `realms` and shares no file with it. The test disc keeps the limit of its room and `rename`, which the tests of `ages` use.

## Consequences

- There are fewer tests to run and no second game of strategy to maintain.
- A game that somebody saved in `examples/lib/realms/` can no longer be played, and git no longer ignores it.
