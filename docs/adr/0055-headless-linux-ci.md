# 55. Install Fyne build headers in Linux CI

Date: 2026-12-13

## Status

Superseded by ADR 0142

## Context

ADR 0047 made `cmd/go65` import `internal/display/window`, which uses Fyne's GLFW driver. That driver is cgo and, on Linux, compiles both the X11 and Wayland backends. A stock `ubuntu-latest` runner has neither the OpenGL nor the Wayland development headers, so `make test` (which covers `cmd/go65`) and `make lint` (whose `go vet ./...` compiles every package) failed to build. The first pull request was also the first time the checks ran, which exposed two more problems: `golangci-lint` was not installed on the runner, so `make lint` silently skipped it, and `TestStartWaitsAtPromptUntilEOF` gave the monitor a fixed 150 ms to print its prompt, which a runner cannot meet.

Gating the window behind a build tag was considered. It would keep CI free of system packages, but `cmd/go65` would then build without a window by default, its coverage would no longer include the window wiring, and every developer build would need the tag.

## Decision

- The `go-unit-tests` and `go-lint` jobs install `libgl1-mesa-dev xorg-dev libwayland-dev libxkbcommon-dev` before running `make`. The `godog` job does not link the window and installs nothing.
- The `go-lint` job builds golangci-lint at the ADR 0046 pin (`v2.16.0`) with the job's Go 1.27.5 into `.bin/`, where `make lint` already looks.
- Tests that wait for emulated ROM output poll for it with a generous deadline instead of sleeping a fixed time.

## Consequences

- Each Linux CI job that compiles the window spends a few extra seconds on `apt-get`.
- The package list lives in one `env` entry in the workflow; a Fyne upgrade that needs more headers changes it there.
- Developers on headless Linux install the same packages to run `make test` and `make lint`.
- Bumping golangci-lint means changing both `mise.toml` and the workflow.
