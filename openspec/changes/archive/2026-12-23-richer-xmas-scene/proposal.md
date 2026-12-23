# Proposal

## Why

`xmas` was written before the machine had sprites and recorded sound. Its tree is plain, its smoke is one flat color, and the train is already on the page at full speed when the scene opens.

## What Changes

- The tree gets garlands, tinsel and ornaments beside its blinking lights. The ornaments are sprites; garlands and tinsel glitter by palette.
- The lights are smaller, a little long, and dangle at different angles from a dark light string.
- The boughs have three greens instead of one.
- Snow-topped mountains stand on both sides of the tree: Mt. St. Helens on the left and Mt. Hood on the right.
- The stars drift as they do seen from Portland, Oregon, looking north: round the pole star, about 40 times as fast as in nature.
- The locomotive has a cylinder and driver rods that turn with its wheels.
- The locomotive's whistle blows steam at the moments the whistle is heard in the recording.
- At random times, from either side, Santa's sleigh flies past in front of the greeting, drawn by four reindeer with Rudolph in front.
- The star on top of the tree is a sprite and glints. The large Christmas star in the sky stays as it is.
- Smoke is a set of sprites that go through shades of gray, from near white at the chimney to dark as they thin out in the night sky.
- A red curtain with a gold fringe hides the page while the scene is set. It lifts to the top as the show begins, just before the train starts, and comes down after the last song. The show then ends and the shell returns; before, the songs went round until a key.
- Eight more songs, for `carols` too, make twenty: Away in a Manger; What Child Is This?; We Three Kings; The Holly and the Ivy; Ding Dong Merrily on High; Good Christian Men, Rejoice; Jolly Old Saint Nicholas; O Come, O Come, Emmanuel.
- The scene opens with the locomotive and its tender standing at the right edge. A one-minute recording of an approaching steam train and its whistle plays, while the train starts from that stop and slowly pulls in, so that the locomotive reaches the left side as the minute ends. Its speed keeps rising, without a jolt, until it reaches the steady speed of today as it leaves, and it drives at the steady speed of today for the rest of the run.
- The first carol starts when the recording is over. If the recording cannot be played, the scene goes on without it.
- A new sound file, `examples/bin/whistle.wav`: 1:00 to 2:00 of the user's own video, with a credit in `NOTICE`. The user owns the rights.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `christmas-demo`: a decorated tree with a sprite star, gray sprite smoke, a recording before the music, and a train that slowly pulls in from the right edge during it.

## Impact

- `examples/bin/xmas.c`, new `examples/bin/whistle.wav` (2.6 MB), `NOTICE`.
- `internal/cc/christmas_test.go` and `features/christmas.feature`: tests that expect the train, smoke or music at the first frame.
- `README.md`, `docs/c.md`, the `xmas` and `examples` slides and the `xmas` picture.
- `examples/bin/carols.h` (the songs, and a shuffle that no longer has to join two rounds). `carols` itself is unchanged. No change to ROM, devices, memory map or dependencies, so `docs/hardware.md` stays as it is and no ADR is needed.
