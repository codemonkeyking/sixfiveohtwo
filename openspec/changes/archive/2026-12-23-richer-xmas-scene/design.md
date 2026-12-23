# Design

## Context

`xmas.c` wakes 60 times a second. Odd passes move the train and the sky, even ones move a puff of smoke. Hires page 2 holds the clean scene, with the train's picture in rows 158–195. Measured over two minutes, the slowest pass takes 10,752 of the 17,050 cycles in a tick, the first frame comes after 2.18 M cycles, and the program is 12.8 KB of the 45 KB it may use.

A sprite is 16×16 with 15 colors from one palette row; SPRDRAW takes at most about 450 cycles and clips (ADR 0119, 0120). `k_wavplay` plays a file with one call, and `SMPBUSY` tells when it is over (ADR 0122).

The user chose the whistle alone first and then the carols. The recording is the minute from 1:00 to 2:00 of the user's own video, played before the carols start. The question about the two stars got no answer of its own, so the plan takes the recommended one: both stay, both shine.

## Goals / Non-Goals

**Goals:** a richer scene inside the same tick, with one memory-manager command a train step as before.

**Non-Goals:**
- The recording on later passes, sounds of the engine, or a train that stops again.
- Changes to `carols.h`, the Christmas star in the sky, the shooting stars, ROM or devices.

## Decisions

**Palette rows.** Rows 1 and 2 stay, and slots 44–47, free today, take garland and tinsel.

| Row | Slots | Use |
|---|---|---|
| 1, 2 | 16–43 | scene, lights, shooting stars, sky star, as today |
| 2 | 44–47 | garland (2), tinsel (2) |
| 3–5 | 48–95 | ornaments: red, blue, gold |
| 6 | 96–111 | star on the tree, then rods, stars in the sky, rock, snow and firs |
| 7–11 | 112–191 | smoke, five grays from near white to dark |
| 12–14 | 192–239 | reindeer, Rudolph, the sleigh and Santa |

**Eleven of the 32 sprites:** two ornaments (plain and striped ball), one star, four sizes of puff, two halves of the sleigh and two gaits of a reindeer. Color comes from the row, so no picture is stored twice. The star is redrawn to fit 16×16, in rows 24–39.

**Ornaments and star are drawn once**, on page 1 before it is copied to page 2. They never move, so they cost nothing later, and smoke in front of the tree is erased as anywhere else.

**Garland and tinsel are pixels, not sprites.** Garlands are swags across each tier with beads that alternate between two slots; tinsel hangs in short strands, also in two slots. Swapping the bright and dim color of a pair makes them glitter with no pixel redrawn, as the lights do. Lights are drawn last, so nothing covers them. Of every six ticks the smoke has the second, the garland the fourth and the lights the last, so their work never adds up; the lights therefore change every 18 ticks instead of 20.

**Lights are five small shapes** of 10 to 13 pixels, one for each angle, drawn row by row from a table, with a dark socket above and a string that sags between neighbors in a row. Rejected: a sprite for each, which would tie the four light groups to palette rows of their own.

**Boughs from a pattern.** Bands of light, middle and dark green droop from the trunk outward, and a table of needle lengths makes their edges ragged. The columns' part is worked out once for eight rows, since doing it for each pixel took 9 seconds.

**Mountains below the shooting stars.** They start at rows 103 and 113, under the lowest shooting star, so its rules hold. Each row is one line of rock, or of snow with a ragged lower edge and ridges that lean out from the peak.

**The stars turn by a small rotation.** Seen from Portland the pole star is 45.5 degrees up, and at the scale of this page that is where the tree's star is. Each step adds 1/256 of one coordinate to the other and back, which goes round in a circle without drifting outward, with no sines and no multiplication. Three of the 84 stars, most of them out of sight, move on each tick that the garland and the lights share, so the whole sky turns in about 38 minutes. A star is drawn only where page 2 holds open sky, and on page 1 only where nothing passes in front. Rejected: real speed, at which a star needs minutes for a pixel.

**Driver rods from 16 small pictures.** They are drawn at the start and kept in main memory, 418 bytes each. Every two columns one is copied into the train's picture on page 2, and the train then moves with its one command. Rejected: drawing rods on page 1 after each step, which flickers and needs clipping.

**Steam by a table of times.** The device tells only whether the recording still plays, so the program counts ticks from its start and looks up five blasts. The two agree because both follow the processor's cycles. The times were measured from the recording: the whistle is a chord near 300, 370 and 480 Hz, while the bell rings at 960, 1040 and 1680 Hz. A test finds the blasts again in the file, so another recording needs another table and the test says so. The jet at the whistle lies in the train's rows and is therefore a part of the train's picture, like the rods; above them it is puffs of the smoke's sprites.

**Santa flies in rows 0 to 21**, above the star on the tree, where nothing else moves; the stars in the sky begin at row 22. One copy from page 2 erases the whole team, and six sprites draw it again, two columns further, 30 times a second. To fly to the left the sprites are mirrored and lined up the other way. The kernal's random numbers, seeded by the time of day, choose the side and a pause of 10 to 78 seconds, or 3 to 37 before the first flight. The order of the first round of songs is drawn before that, so it stays the same as in `carols`.

**The curtain's folds are the same in every row**, so moving it means moving only its hem: a few rows of cloth, the scene from page 2 behind the hem, and the hem with its see-through color. That is five or six commands a step, two rows a step. It is shown first and the scene is drawn on page 2 behind it, which hides the 5 seconds that takes. Smoke, Santa and shooting stars wait until it is up. The train is clipped to what the curtain leaves open. Sky stars need no care, as they are drawn only where the page shows sky. Nothing new starts to fly during the last song, and the chimney stops with it.

**Eight songs from a melody and chords.** A script made the harmony, from chord tones below the melody, and the bass, from the roots, by the rules that the tests check. The songs are plain tables like the others, 2.6 KB together. All eight tunes are from before 1900.

**Smoke: one erase, then draw all.** Every third even pass ages all puffs. One rectangle copied from page 2 covers every puff, then `k_sprdraw` draws each, oldest first. Rejected: erasing each puff by itself, as today, because 16×16 boxes overlap and would cut holes in their neighbors. The rectangle is clipped to the page and ends at row 157, so it never touches the train's rows; a new puff's sprite has its bottom row there. Puffs stay below row 102, the lowest a shooting star reaches.

**Smoke gets darker with age.** Steam is bright at the chimney and fades into a dark sky, so the darkest gray comes last. Each gray row has a light, a middle and a dark shade, which gives the puff some shape. Five puffs, fifteen ages, three ages a gray.

**The speed rises along one smooth curve.** Each train pass adds a step to the acceleration, the acceleration to the speed and the speed to a fraction of a column; a carry moves the train one column. The acceleration starts with a small push, so that the train is seen to move within a few seconds. So it creeps at first and gains speed faster and faster. The push and the acceleration's step are chosen so that 1,800 passes, one minute, cover the 214 columns from the start, where the tender just fits on the page, to the left edge; the speed is then about 9 columns a second. From there the acceleration grows by a larger step, still without a jolt, so that the speed reaches one column a pass (30 a second) about 15 s later, as the caboose leaves, and stays there.

| Seconds | 10 | 20 | 30 | 40 | 50 | 60 | 75 |
|---|---|---|---|---|---|---|---|
| Columns covered | 3 | 16 | 40 | 79 | 136 | 214 | 470 |
| Columns a second | 0.7 | 1.8 | 3 | 5 | 7 | 9 | 30 |

Steps stay one column with one command, and passes without a carry draw nothing. Rejected: a rise with no push, which leaves the train standing for ten seconds, and a constant crawl, which does not look like a start.

**Opening.** The train, lights, sky, smoke and key check run from the first frame; only the music waits. `carol_open` runs first, for the timer and the order of songs. After the first frame the program sets `SNDROOM` to 0 and `SNDVOL` and `SMPVOL` to 15, as loud as it was recorded, and calls `k_wavplay("/bin/whistle.wav")`. When `SMPBUSY` clears, and at least one second has passed, it restores `SNDROOM` to `VENUE` and `SNDVOL` to `LOUD` and starts the first song. An error from `k_wavplay` leaves `SMPBUSY` clear, so the same path covers a missing file. The key path calls `k_wavstop`. The train keeps time by passes, not by the sound, and the two agree because both follow the CPU's cycles. Rejected: a fixed wait for the music, which goes wrong if the recording is changed.

**The recording** is the whole minute the user chose: mono, 16 bits, 22,050 Hz, 2,646,044 bytes, with a fade of 0.5 s in and 1 s out, a peak of -0.8 dB and the video's metadata left out. The train comes nearer for about 18 s before the first loud whistle. It is already cut, with the pinned `ffmpeg`: `-ss 60 -t 60 -map 0:1 -map_metadata -1 -af afade=t=in:d=0.5,afade=t=out:st=59:d=1 -ac 1 -ar 22050 -c:a pcm_s16le -bitexact`. `NOTICE` keeps the command beside the credit. The file sits in `examples/bin` beside `xmas.c`. The device streams it, so its length costs the program nothing.

**Tests get files.** WAVPLAY reaches files through the file device, so the Go tests connect a small file port that holds one short `.wav`, or none, which gives an error and starts the music at once. That keeps most tests fast and independent of the recording. Godog runs with a mounted root and the real file.

## Risks / Trade-offs

- [A recording in an MIT repository needs clear rights] → The user recorded it and owns the rights. `NOTICE` says so.
- [The smoke pass now draws five sprites] → Measured: the slowest pass over two rounds of songs takes 15,577 of 17,050 cycles. The test of every pass guards the tick.
- [Many tests take the first frame as the train's start] → A helper runs the show until the whole train is on the page at steady speed.
- [The music starts later than today] → `carols` and `xmas` still play the same notes in the same order, which a test compares by note and not by time.
- [The binary file adds 2.6 MB to the repository] → Accepted once; settle the cut before the first commit, since history keeps every version.
