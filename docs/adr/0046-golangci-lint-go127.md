# 46. Pin golangci-lint that can typecheck Go 1.27

Date: 2026-12-09

## Status

Superseded by ADR 0142

## Context

ADR 0040 pinned golangci-lint `2.6.1`. Go 1.27.5 writes export data version 5. That linter’s bundled `x/tools` only reads version 2, so `make lint` failed typecheck on `import "embed"` (and every other stdlib import). The Makefile swallowed the dump and treated gofmt/vet as enough.

## Decision

Pin golangci-lint `2.16.0` in `mise.toml` (floor `2.14.0`, which first reads export data v5). `make lint` requires a clean `golangci-lint run`; it does not ignore export-data errors.

## Consequences

- `mise install` / `mise exec -- make lint` uses a linter that can load Go 1.27.5 packages.
- Contributors still change the pin only with an ADR.
