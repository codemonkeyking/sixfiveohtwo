# Spec Delta

## MODIFIED Requirements

### Requirement: /dev holds null, zero, tty, rtc and random
The OS file system MUST provide `/dev/null`, `/dev/zero`, `/dev/tty`, `/dev/rtc`, `/dev/random` and `/dev/serial` whatever the mounted root holds. `readdir` of `/dev` MUST list them as files of size 0 after the standard streams.

#### Scenario: Listing /dev
- **WHEN** the shell runs `ls /dev`
- **THEN** it lists `stdin`, `stdout`, `stderr`, `null`, `zero`, `tty`, `rtc`, `random` and `serial`
