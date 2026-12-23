# go-mp3 v0.3.4, corrected

A copy of [github.com/hajimehoshi/go-mp3](https://github.com/hajimehoshi/go-mp3) v0.3.4, under the Apache License 2.0 in `LICENSE`, without its tests, example and README. `go.mod` in the root points the module here (ADR 0126).

One thing is changed, in `FrameSize` of `internal/frameheader/frameheader.go`: an MPEG-2 frame with padding was read a byte short, which garbled most files at 22,050 Hz. When a release has this right, remove this directory and the `replace` line.
