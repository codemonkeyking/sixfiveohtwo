# 198. A card for every lunar year, from a table

Date: 2026-12-28

## Status

Accepted

## Context

The card of [ADR 0167](0167-lunar-new-year-card.md) was for 2027 only: the goat was a function, and its character and the greeting were fixed. The Lunar New Year is from January 21 to February 20, and its day follows from the moon and the sun.

## Decision

- **The clock chooses the year.** The card is for the new year that comes next, or for the last one while its festival of 15 days goes on. Rejected: the year of the calendar, which would show an old card from March to December.
- **The dates are a table** of the days after January 20, one byte a year, from 2026 to 2060. They are those of the Hong Kong Observatory. Rejected: calculating them, which takes far more code than 35 bytes.
- **The greeting shows the days of the festival**, such as "Feb 6 - 20", its first and its 15th.
- **A year outside the table is an error**, with the year in the message, before anything is drawn. `lunar 2030` shows the card of another year.
- **Animals are data.** `examples/lib/lunar/animals.h` has a list of shapes for each: polygons, discs, ovals and boxes, in gold, or in red to cut them out. One routine draws a list, and plays the music between two shapes. Rejected: a function for each animal, whose calls with five arguments are long in mini-C.
- **The goat stays as it was**, pixel for pixel, which a test checks.

## Consequences

- The table ends in 2060. A later year takes one byte and a new `LAST`.
- Another picture on the disc needs no code, only a list.
- Tunes, colors and wishes are the same each year.
