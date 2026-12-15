## Decisions

- **Place: a host cache directory, not beside the source.** ADR 0071 keeps build files outside the mounted root, a root may be read-only, and a `name.c.o` beside the source would show in `ls` and could be run as a program. The entry is `<cache>/<sha256 of the absolute source path>.img` plus `.dep`. `$GO65_CACHE` overrides the directory.
- **Staleness is modification time**, as requested: the entry is fresh when its image time is not before the time of the source, of every path in `.dep`, and of the toolchain files (`go65.lib`, `go65.cfg`, `include/go65.h`, `bin/cc65`, `bin/ca65`, `bin/ld65`). A missing or unreadable `.dep` means stale.
- **Dependencies** come from `cc65 --create-dep` (present in V2.19), parsed from its first make rule.
- **Failure.** Compile errors return the error and write nothing. Saves go to a temporary file in the cache directory and are renamed, so a partial entry never exists. A save error is ignored.
- The existing `Toolchain.Compile` stays uncached; a new `CompileCached` wraps it so tests of the compiler itself are unchanged.

## Risks

- Mtime has one-second filesystem granularity on some hosts: an edit within the same second of a compile can be missed. Accepted; the rule is `image time before source time` means stale, equal counts as fresh.
