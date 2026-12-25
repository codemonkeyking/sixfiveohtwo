# 126. The sound device decodes MP3 files

Date: 2026-12-23

## Status

Accepted. Extends ADR 0122. Its decoder is superseded by ADR 0136.

## Context

WAVPLAY and `play` took PCM `.wav` files only ([ADR 0122](0122-play-wav-files.md)). A minute of the train in `xmas` was 2.6 MB, and 0.6 MB as an MP3. A 1 MHz 6502 cannot decode MP3 while it plays. Go's standard library has no decoder.

`xmas` counted the frames it showed to know when the whistle blows. The build from `mcc` shows fewer frames than there are ticks while the recording plays, so its steam came up to 3.1 s late.

## Decision

- **`github.com/hajimehoshi/go-mp3` v0.3.4 decodes.** It is pure Go under the Apache 2.0 license, by the author of oto, which the speaker uses. Rejected: a decoder of our own, much code for no gain; ffmpeg, which is optional; and libraries that need cgo.
- **It is a corrected copy in `third_party/go-mp3`**, a module of its own that `go.mod` points to. v0.3.4, the latest release, reads an MPEG-2 frame with padding a byte short, which garbles most files at 22,050 Hz, `whistle.mp3` among them. One line is changed. Rejected: a fork from somebody else, with much more changed. When a release has it right, the copy can go.
- **`SMPMP3`, 4, stored to `SMPCMD` plays the open file `SMPHND`** from its first frame. The device sets `SMPCTL` and `SMPPER` for it, so no header or division is in ROM. The file is gone from its handle even when it is refused, but a refusal leaves what plays alone.
- **Our own scan of the frame headers decides and counts.** It skips ID3v2 tags and zeros, takes MPEG-1 and MPEG-2 Layer III at 16,000 to 48,000 Hz, and wants a second frame or the end of the file after the first. The sound ends at the first thing that is not a whole frame of the same rate. So the length is known at the start, and `SMPBUSY` ends on its cycle though nobody listens. go-mp3 looks for a frame anywhere, and could take a picture for sound.
- **The renderer gets 16-bit stereo**, decoded as it reads. A file nobody hears is not decoded. An error or a panic in the decoder leaves silence.
- **WAVPLAY looks at the first four bytes.** What is not `RIFF` it offers to the device. It keeps its name and address, so `play` and `k_wavplay` take MP3 files with no change. Rejected: an entry of its own, which makes every program choose.
- **`xmas` plays `whistle.mp3`, and times the steam by `TMRCNT`**, which counts missed ticks too. Rejected: a table of times fitted to the build from `mcc`, which would be wrong for cc65's and drift with the next change.

## Consequences

- 21 bytes of ROM are used; 867 are free.
- The decoder uses floating point, and Go may round it differently on arm64 and amd64. Recordings are the same byte for byte on one computer, but tests pin no hash of decoded sound. They compare noise at 22,050 Hz with what ffmpeg decodes, since a pure tone did not show the garbling.
- MPEG-2.5 (below 16,000 Hz), Layers I and II, free bit rate, and MP3 inside a `.wav` file give `EINVAL`. The silence an encoder adds, up to about 0.1 s, is heard.
- In hardware the bridge microcontroller decodes, or a decoder chip beside it.
- The train in `xmas` still moves by frames, so in the build from `mcc` it reaches the left edge about 3 s later.
