# Design

## Context

The programs have specs, and `orbits` a model that its tests compare bit for bit.

## Goals / Non-Goals

**Goals:** the same programs and keys, less code, shown with today's calls.

**Non-Goals:** new games, a hires `snake`, other physics.

## Decisions

- **`life` builds the next page beside the shadow page** and moves it over with one main-memory move. Both pages hold the panel and the banner, so these are painted once. A test compares 150 generations with a model of the rules.
- **`orbits` waits for six timer ticks of 17,833 cycles a frame.** FOVAL halved the work, and the mission's constants are fitted to frames of 107,000 cycles. Fitting them again for shorter frames was rejected: it changes the flight for smoother motion of a few pixels.
- **Sounds use an envelope with a sustain level of 0,** so a note ends by itself and no game waits for it.
- **`vi` takes its error texts from SYSERRT,** as the shell does.

## Risks / Trade-offs

- [SYSERRT now has a user outside the shell, which the backlog item to move it has to respect] → Noted there.
