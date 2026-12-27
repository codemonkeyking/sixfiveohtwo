# Spec Delta

## ADDED Requirements

### Requirement: cc builds xmas
`cc xmas.c` MUST build `xmas` with `cpp`, `mcc` and `asm`. It MUST show the recorded page on every frame of its first 1,500, in at most 1,530 ticks.

#### Scenario: The frames are known
- **GIVEN** `xmas` started at the time of day that a test sets
- **WHEN** it has shown 1,500 frames
- **THEN** every frame was the recorded one, and at most 1,530 ticks have passed

### Requirement: Slow passes do not slow the music
When a pass of `xmas` takes more than a tick, the music MUST play the ticks it missed in the next one, so that every note starts within three ticks of its time in the song.

#### Scenario: A whole show
- **WHEN** all twenty songs have played, while the train, the sky and Santa move
- **THEN** no note started more than three ticks early or late

## MODIFIED Requirements

### Requirement: Steam follows the whistle
Steam MUST leave a whistle on the locomotive while the whistle is heard in the recording, starting and ending within 0.3 seconds of each blast, and at no other time. This MUST hold however many ticks the frames miss.

#### Scenario: A minute of recording
- **WHEN** the recording plays from start to end
- **THEN** there is steam at the whistle during each blast, the two short ones included
- **AND** there is none while only the engine or its bell is heard

#### Scenario: No recording
- **GIVEN** the recording is missing
- **WHEN** `xmas` runs
- **THEN** the whistle blows no steam

#### Scenario: Built inside the machine
- **GIVEN** `xmas` built with `cpp`, `mcc` and `asm`
- **WHEN** the recording plays from start to end
- **THEN** the steam starts and ends within 0.3 seconds of each blast, the last one included

### Requirement: xmas pages its opening and its curtain
`xmas` MUST keep the code that sets its scene and moves its curtain in segments of its image, and the code of its frame loop in main memory.

#### Scenario: The whole show
- **WHEN** `xmas` runs to its end
- **THEN** its notes are those of its songs, the curtain is down at the end, and no file is left open

### Requirement: The scene is loaded from a file
`xmas` MUST read its finished scene from `/lib/xmas/scene`, and MUST be ready to lift the curtain within 2.5 seconds. That file MUST be what `/lib/xmas/scene.c` writes.

#### Scenario: A quick start
- **WHEN** `xmas` starts
- **THEN** the closed curtain shows within half a second and the scene behind it is ready within 2.5 seconds

#### Scenario: The scene is drawn again
- **WHEN** `./lib/xmas/scene.c` runs in the shell
- **THEN** it prints `scene: done` and `lib/xmas/scene` is unchanged

#### Scenario: No scene file
- **GIVEN** a root whose `/lib/xmas/scene` is missing or too short
- **WHEN** `xmas` runs
- **THEN** it prints `xmas: cannot read the scene` on the text page and returns

## REMOVED Requirements

### Requirement: The scene builds inside the machine
**Reason**: It compared with the build from cc65; see `cc builds xmas`.
**Migration**: None.
