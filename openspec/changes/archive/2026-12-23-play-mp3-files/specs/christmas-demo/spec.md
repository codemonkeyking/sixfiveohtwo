# Spec Delta

## MODIFIED Requirements

### Requirement: Steam follows the whistle
Steam MUST leave a whistle on the locomotive while the whistle is heard in the recording, starting and ending within 0.3 seconds of each blast, and at no other time. This MUST hold for the cc65 build and for the build that `cc` makes, however many ticks their frames miss.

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
