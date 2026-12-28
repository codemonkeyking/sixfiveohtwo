# tune.h

`#include <tune.h>` plays tables of notes on the three sound voices ([ADR 0178](adr/0178-a-player-for-tunes.md)). `carols`, `xmas` and `lunar` use it. `abc` makes the tables from [abc notation](https://abcnotation.com).

```c
#include <six.h>
#include <tune.h>
#include "scale.h"              /* abc scale.abc > scale.h */

static const struct tune_voice flute = { SNDPUL, 0x80, 0x34, 0xA6, 0, 0, 0, 14, 0 };

int main(void)
{
    tune_open();
    tune_voice(1, &flute);
    tune_part(1, scale);
    tune_start(scale_tempo, 1);
    do {
        TMRHALT = 0;            /* sleep to the next tick */
        TMRSTAT = 0;
    } while (!tune_run());
    tune_close();
    return 0;
}
```

## Functions

| Function | What it does |
| --- | --- |
| `tune_open()` | Starts the timer at 60 ticks a second |
| `tune_voice(voice, how)` | Gives voice 1, 2 or 3 its sound. The struct is copied |
| `tune_part(voice, table)` | What the voice plays from the next `tune_start` on. Before the first call, and with 0, the voice has no part, and the player leaves its registers alone |
| `tune_start(tempo, rounds)` | Starts all parts with the next tick: so many ticks to a unit of length, and so many times. 0 rounds go on until `tune_stop` |
| `tune_tick()` | Plays one tick. Returns 1 when the tune is over, else 0 |
| `tune_run()` | Plays the ticks that the timer has made since the last call or the start, and returns the same. A program whose picture takes more than a tick keeps its time with it. It has to be called at least once in four seconds |
| `tune_stop()` | Ends the tune, and its voices let go |
| `tune_close()` | Turns the three voices and the timer off |
| `tune_note(voice)` | The note of its table that the voice plays, or 0 |
| `tune_period(note)` | The period of a note in cycles, for `SNDPER` |

A tick on which three notes start takes about 1,500 cycles, and one between notes about 400. A function that `irq_every` calls may call `tune_tick` ([mini-c.md](mini-c.md#interrupts)). The program itself calls `tune_voice`, `tune_part` and `tune_start` before `irq_every` then, `tune_stop` after `irq_stop`, and no `tune_open`.

## Tables

A table is pairs of a note and its length in units, and ends with two zeros. Notes count semitones up from C1, which is 1: C4 is 37, A4 is 46 (440 Hz), and 0 is a rest, in which the note before fades. A length is 1 to 255. The tune is over when the first of its voices is, so all should last equally long.

## Voices

| Member of `struct tune_voice` | What it is |
| --- | --- |
| `wave` | `SNDTRI`, `SNDSAW`, `SNDPUL` or `SNDNOI` |
| `duty` | `SNDDUTY`, the pulse width |
| `attack` | `SNDAD`: attack and decay |
| `sustain` | `SNDSR`: the level, and the release at a rest and at the end |
| `shift` | Semitones to add to each note; -12 is an octave lower |
| `breath`, `quick` | So many ticks before the same note comes again the voice lets go, with `quick` as `SNDSR`. It has to be less than the tempo. With 0 it only starts the envelope anew |
| `sway` | A note that lasts longer than so many ticks gets a vibrato. 0 is none |
| `wide` | The pulse width goes from `duty` up to this and back, a step every other tick. 0 is none |

The volume, the filter and the room are the program's.

## abc

`abc file` prints C: for each tune of the file a macro such as `scale_tempo`, the ticks of a unit, and a table for each voice, named after the title in small letters (`scale`, or `scale_1` and `scale_2`). `abc -s file` prints the same as `asm` source. The unit is the longest that all lengths are a multiple of, and the ticks are rounded, so a tune with triplets of sixteenths may play a little faster or slower than `Q:` says.

```
X:1
T:Scale
M:4/4
L:1/8
Q:1/4=100
K:G
|: G2 AB c2 d>e | (3fed c2 B2 A2 :| G8 |]
```

It knows:

- `X:` starts a tune, `T:` names it, `M:` is the meter, `L:` the unit length, `Q:` the tempo, `K:` the key with its mode, and `V:` one of up to three voices. `M:`, `L:`, `K:` and `V:` also work inside a line, as in `[K:Em]`.
- Notes such as `C,` `C` `c` and `c'`, with `^` `_` `=`, which last to the bar, lengths, `>` and `<`, ties, tuplets, `z`, `x` and `Z`.
- Repeats `|:` `:|` `::`, and first and second endings.
- Chord names, decorations, grace notes, slurs and words are skipped, and of a chord it takes the first note.

A note may last 255 units, and a voice have 1,200 notes with its repeats. What it does not know, such as `&`, is an error with the line. `examples/lib/lunar/tunes.abc` has five tunes.
