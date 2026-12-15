## 1. Cache

- [x] 1.1 Confirm `cc65 --create-dep` works in the pinned build; add it to the compile step in `internal/cc/cc.go` and read the dependency list.
- [x] 1.2 Add `Toolchain.CompileCached(src, cacheDir)`: lookup, mtime check against source, deps, and toolchain files, atomic save (temp + rename), ignore save errors.
- [x] 1.3 In `cmd/go65/main.go`, pick the cache directory (`$GO65_CACHE`, else `os.UserCacheDir()/go65`) and set `fsys.Compile` to the cached compile.
- [x] 1.4 Tests in `internal/cc`: hit, stale source, stale header, stale toolchain file (touch `go65.h` copy), failed compile writes nothing and ignores an old image, read-only cache dir.

## 2. Docs and checks

- [x] 2.1 ADR 0078; add it to `docs/adr/README.md` and the AGENTS.md list; note the cache in the `c-toolchain` description if the deck mentions compile time.
- [x] 2.2 Update deck `glance` (ADR count) and `next`.
- [x] 2.3 Run `make test`, `make lint`, `make bdd`.
