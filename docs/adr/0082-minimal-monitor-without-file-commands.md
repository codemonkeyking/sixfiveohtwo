# 82. The monitor has no file commands

Date: 2026-12-16

## Status

Accepted

## Context

The monitor had four commands that only the host could carry out: `A path` and `RUN path` (assemble a file, ADR 0062) and `L` and `S` (load and save, ADR 0010 and 0066). The question was whether other monitors of the period have them.

| Monitor | Assemble | Load | Save | Source |
| --- | --- | --- | --- | --- |
| Apple ][+ Autostart ROM | No (the mini-assembler is in the Integer BASIC ROMs) | `R`, cassette | `W`, cassette (`L` disassembles) | [ROM listing](https://6502disassembly.com/a2-rom/AutoF8ROM.html), [reference manual](https://archive.org/stream/Apple_II_Reference_Manual_1979_Apple/Apple_II_Reference_Manual_1979_Apple_djvu.txt) |
| Apple 1 Woz Monitor | No | No | No | [listing](https://www.sbprojects.net/projects/apple1/wozmon.php) |
| Supermon64 on the C64 (an add-on) | `a` | `l` | `s` | [README](https://github.com/jblang/supermon64) |

## Decision

Remove `A path`, `RUN path`, `L` and `S` from the monitor, with their ROM code and host services, and follow the minimal style of the Woz Monitor. The survey does not force this: the Apple ][+ can load and save. It is a choice to keep the monitor small. Request codes 2, 3, 11 and 12 are retired, not reused. One-line assembly (`address: instruction`) stays.

## Consequences

- A monitor-only session (`go65` with no files and no `-root`) cannot load or save files. Under `go65 -root`, the shell's `mon path` loads a file and `./file` runs one. Those use their own services and do not change.
- Nothing saves memory to a file. A shell command for that would be a separate change.
- The `$F000` monitor ROM goes from 65 to 328 bytes free before the yield at `$F7F0`. Nothing is planned for the space yet.
- Supersedes ADR 0062. Removes the monitor's `L` and `S` from ADR 0010 and 0066; the load image format itself stays for the shell.
