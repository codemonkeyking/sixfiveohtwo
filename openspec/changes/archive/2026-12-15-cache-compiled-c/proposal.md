## Why

The shell compiles a `.c` file with cc65, ca65, and ld65 on every run (ADR 0071), about half a second or more each time. Reusing the compiled image until the source changes saves that.

## What Changes

- After a successful compile, `internal/cc` saves the load image in a host cache directory outside the mounted root, with the list of files the build read.
- A later run loads the saved image unless the source, any file the compiler read (local `#include "..."` headers, `go65.h`), or the toolchain (`go65.lib`, `go65.cfg`, the cc65 binaries) is newer than the image.
- A failed compile saves nothing and does not reuse a stale image. An unwritable cache directory only skips saving; the program still runs.
- ADR 0078 records the cache place and staleness rule.

## Capabilities

### New Capabilities
- None.

### Modified Capabilities
- `c-toolchain`: adds the compile cache.

## Impact

- `internal/cc` (cache lookup and save, dependency list from `cc65 --create-dep`), `cmd/go65/main.go` (wire the cached compile; cache dir from `$GO65_CACHE`, else `os.UserCacheDir()/go65`).
- Docs: ADR 0078 and its index entries, deck slide `examples`/`next` if they mention compile time.
