# Tasks

Write each task's test first and see it fail for the expected reason. Run the full gates in group 5 only.

## 1. Whistle recording

- [x] 1.1 Cut 1:00 to 2:00 of the user's video to `examples/bin/whistle.wav`. `ffprobe` shows 60 s of mono 16-bit sound at 22,050 Hz with no metadata.
- [x] 1.2 Add a test that `examples/bin/whistle.wav` is mono, 16 bits, 22,050 Hz and 60 s, starts and ends near silence and does not clip, and add the credit and the command to `NOTICE`. The test passes, and the user has heard the file and agrees.

## 2. Tree

- [x] 2.1 Test the garland on each tier, the tinsel, at least 8 ornaments in three colors on the tree, at the first frame; then draw them, ornaments as sprites in rows 3–5. Update the tier test for the new slots. Tests pass, and the first frame still comes within 5 s.
- [x] 2.2 Test that the star's pixels are in palette row 6, centered on column 160, below the greeting and above the tiers; then draw it as a sprite and remove the old star. Tests pass.
- [x] 2.3 Test that garland, tinsel and star change color within 60 frames with the tree's pixels unchanged; then add the glitter. Tests pass.
- [x] 2.4 Test that the 20 lights are 8 to 14 pixels, longer than wide and at five or more angles; then draw them so, on a string. Tests pass.
- [x] 2.5 Test three greens in every part of the tree; then draw the boughs. Tests pass, and the first frame comes within 5 s.
- [x] 2.6 Test the two mountains, their snow, rock and tops; then draw them. Tests pass.
- [x] 2.7 Test that the stars turn around the pole and stay behind everything; then move them. Tests pass, and every pass stays within a tick.

## 3. Train and smoke

- [x] 3.1 Test the first pass: only the locomotive and the tender in view at the start, the locomotive's front within 10 columns of the left edge after 60 s give or take one, more columns in each 10 s than in the 10 before, more speed gained in the second half minute than in the first, no step over one column, steady speed on the second pass, and at most one command a step; then add the rising speed and start the train at column 214. Move the tests that need the whole train or steady speed to a helper that waits for it. Tests pass.
- [x] 3.2 Test the smoke: at least three puffs in mid-page, each darker than the younger one below, all grays, at least five shades over a puff's life, cut off at both edges with nothing on the opposite side, the train's rows untouched, and the scene restored behind it; then replace the row-by-row puffs with sprites. Tests pass.
- [x] 3.3 Test that the driver rods go round with the wheels and nothing else in the train changes; then add them. Tests pass.

## 4. Opening

- [x] 4.1 Give the test harness a file port that holds one file, so WAVPLAY finds a test's `.wav`, or none by default. The existing `carols` and `xmas` tests pass with it.
- [x] 4.2 Test the opening: no note while the recording plays, the first song within a second of its end, the recording played only once in three minutes, music within 2 s when the file is missing, the room back on for the music, and a key during the recording ending the program within two ticks with the sample stopped; then add the wait. Tests pass.
- [x] 4.3 Add a Godog scenario in `features/christmas.feature` that starts `xmas` from the shell with the real recording and quits during the whistle, and give the present scenario the file and enough time for a note. Both pass.
- [x] 4.4 Update the header comment of `xmas.c`, and its lines in `README.md` and `docs/c.md`. Raise the `-cycles` of the `xmas` video example in `README.md` by the minute of the opening. They describe the new scene.
- [x] 4.5 Test that steam leaves the whistle during each blast that the test finds in the recording, and at no other time; then add the whistle, its jet and its puffs. Tests pass.
- [x] 4.6 Test Santa's flights: four reindeer, the lead one with a red nose, above row 22, moving legs, the greeting restored, and random times and sides over four runs, the recording included; then add them. Tests pass, and every pass stays within a tick.
- [x] 4.7 Test the melodies, harmony and bass of eight more songs; then add them to `carols.h`. Tests pass.
- [x] 4.8 Test the curtain: shown within a second, up before the train starts, never back, down after the last song, and the show ending by itself with every song played once; then add it. Tests pass, and every pass stays within a tick.

## 5. Integration

- [x] 5.1 Run the test of every pass over two rounds of songs; none reaches 17,050 cycles. Note the slowest pass in the change's summary.
- [x] 5.2 Run `make test`, `make lint` and `make bdd`; all pass.
- [x] 5.3 Record the first two and a half minutes with `-video` and let the user watch and listen: the whistle's level, the start of the train, the grays and the decorations. The user agrees.
- [x] 5.4 Take a new picture with `-screenshot` while the whole train is on the page, upload it to the deck, update the `xmas` slide, the `examples` slide and `next`, and republish those files. The live deck shows them.
