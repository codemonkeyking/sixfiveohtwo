# tune-player Specification

## Purpose

`<tune.h>` plays tables of notes on the three sound voices for C programs, among them `carols`, `xmas` and `lunar`.

## Requirements

### Requirement: A C program plays tunes with tune.h
A program with `#include <tune.h>` MUST be able to play a table of notes on each of the three voices at once. A table is pairs of a note and its length in units, and ends with two zeros. Notes count semitones up from C1, which is 1, and 0 is a rest. Each note MUST be within 0.5% of its pitch from C1 to C7, and MUST start on the tick that its lengths and the tempo give.

#### Scenario: Three parts
- **WHEN** three voices get a table each and `tune_tick` is called 60 times a second
- **THEN** each voice plays its notes, and notes on the same tick start within 200 cycles

#### Scenario: Rounds
- **WHEN** a tune is started with 2 rounds
- **THEN** it plays twice without a gap, and then `tune_tick` returns 1 and the voices let go

### Requirement: A voice has a sound of its own
Each voice MUST take its waveform, pulse width, envelope and transposition from a `struct tune_voice`, and, where they are not 0, a breath before a repeated note, a vibrato on long notes and a sway of the pulse width. A voice without notes MUST be left alone.

#### Scenario: A repeated note
- **WHEN** a voice with a breath of 2 ticks plays the same note twice
- **THEN** the first lets go 2 ticks before the second starts

### Requirement: The player is fast enough for an animation
A tick on which three voices start a note MUST take at most 2,500 cycles, and `tune_tick` MUST work when a function that `irq_every` calls calls it.

#### Scenario: In an interrupt
- **WHEN** `irq_every(17050, music)` plays a tune while the program computes
- **THEN** the notes start in time, and the program computes what it did without the music
