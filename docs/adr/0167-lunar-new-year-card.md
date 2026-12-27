# 167. A Lunar New Year card whose drawing calls its music

Date: 2026-12-27

## Status

Accepted

## Context

The owner asked for a card like `xmas` for the Lunar New Year, with its themes and its music. The best-known songs for the day, such as Gong Xi Gong Xi (1945) and the Spring Festival Overture (1955), are probably under copyright still, and the repository is public. A dragon dance also moves far more than anything in `xmas`: 21 pictures in each pass.

## Decision

- **Traditional tunes only**: Fengyang Flower Drum, Mo Li Hua, Zizhu Diao, and two songs for the New Year itself, Bai Xinnian from Shanxi and Da Qi Luozi Ying Xinnian from Jiangsu. The notes follow folk song collections, which `NOTICE` names. The accompaniment is our own and follows from the tune: a plucked voice has its note at every beat an octave lower, as players of one tune do in China, so there is no second part to store. Voice 3 is the drum and the cymbals.
- **The drawing calls the music.** A pass takes three to four ticks, so music by the pass, as in `xmas`, would stumble. `play()` looks at the timer's count and plays what has passed, and the drawing calls it between two pictures. A note is at most 5 ms late. An interrupt would be exact, but handlers cannot be written in C.
- **Pictures as bytes.** The sprites are drawn once into bank 1, as they are and mirrored, with a byte a pixel. From there the memory manager copies one, see-through, with three stores. `k_sprdraw` draws only what crosses the edge of the page.
- **Fireworks by palette.** They are drawn once in the color of the sky, in eight rings with a slot each. A burst is a strip of colors that slides over the slots, 32 bytes a step.
- **Sprites and characters are text and strokes in the source**: a sprite is 16 strings, and a character a list of brush strokes. No font and no tool is needed for them.
- **There is no scene file.** The kernal draws the square in four seconds behind the closed doors, for which `xmas`, whose boughs choose a color for each pixel, needed sixteen.

## Consequences

- The card is for 2027, the Year of the Goat. Another year needs another animal, two characters and a line of text.
- The dragon moves 15 to 20 times a second, and the lanterns half as often.
- The three examples with music have a player each. A library that plays tunes would save the next one the work.
