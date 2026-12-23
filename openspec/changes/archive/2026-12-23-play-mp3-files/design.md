# Design

## Context

See proposal.md for why. `SMPFILE` (ADR 0122) hands an open file to the device: `internal/computer` works out from cycles alone when it is over, through `sound.Timeline`, and the renderer reads the bytes only when someone listens. Both need the number of bytes when the file is taken. An MP3 header does not give it.

Tried with go-mp3 v0.3.4 while planning: `whistle.mp3` (MPEG-2, 22,050 Hz, mono, ID3v2.2) decodes completely, 60 s in about 0.15 s, with the same bytes each run. Files made by ffmpeg at 16, 24, 32 (variable bit rate), 44.1 and 48 kHz decode too; 11,025 Hz is refused as MPEG-2.5. 450 randomly damaged files gave errors or odd sound but no panic. The decoder always gives 16-bit stereo.

`xmas` counts a tick for each frame it shows and compares that with a table of the blasts. Measured while planning, with the MP3's sound decoded to a WAV file and `xmas` built by each compiler, in seconds from the start of the recording:

| Blast | Table, moved 3 ticks | Steam, cc65 | Steam, mcc | Steam, mcc, by `TMRCNT` |
| --- | --- | --- | --- | --- |
| 1 | 17.95 | 17.94 | 18.16 | 18.05 |
| 2 | 30.55 | 30.54 | 31.56 | 30.60 |
| 3 | 38.75 | 38.74 | 40.50 | 38.78 |
| 4 | 42.65 | 42.64 | 44.51 | 42.70 |
| 5 | 55.15 | 55.14 | 58.28 | 55.18 |

mcc's build shows 3,000 frames in 53.1 s instead of 50.0. The columns for the table and for `TMRCNT` have the 3 ticks added; the other two were run with the old table, so they are 0.05 s early against the MP3. The sound in the MP3 is 1,057 samples (47.9 ms, 3 ticks) later than in the WAV file, the same at seven places from 5 to 55 s.

## Goals / Non-Goals

**Goals:** WAVPLAY's contract holds for MP3: one call, no cycles, exact end. The renderer and the timeline do not learn about MP3.

**Non-Goals:** an own decoder; the same bytes on different processors; removing the silence an encoder adds (up to about 0.1 s).

## Decisions

- **Decoder: `github.com/hajimehoshi/go-mp3` v0.3.4.** Pure Go, no cgo, Apache 2.0, by the author of oto, which the speaker already uses. It is a copy in `third_party/go-mp3` with one line corrected: the release reads padded MPEG-2 frames a byte short, which garbled `whistle.mp3`. Rejected: writing one (Huffman tables, IMDCT and a filter bank, a lot of code for no gain); ffmpeg, which is optional and only for recording video; cgo libraries, which complicate the builds.
- **An own scan of the frame headers decides and counts.** `internal/sound` skips ID3v2 tags and zero padding, then walks from header to header. A file is accepted when the first frame is Layer III of a supported version, rate and bit rate and is followed by the end of the file or a frame of the same version and rate. The walk ends at the first thing that is not such a whole frame. The bytes are frames × 1,152 (MPEG-1) or 576 (MPEG-2) × 4. go-mp3's own `Length` is not used: it searches for a frame anywhere, so it could take a picture for sound, and it counts a frame that is cut off. The scan reads headers only.
- **The sink gets decoded bytes.** The computer passes the sink an `io.ReadCloser` that is given just the frames and opens the decoder at the first read. The renderer sees a 16-bit stereo file, and a run nobody hears decodes nothing. A decoder error or panic ends the reader, which the renderer already plays as silence.
- **A new command, and the device sets the format.** `SMPMP3` = 4 stores `$07` to `SMPCTL` and 261,888,000 / rate to `SMPPER`, and tells the sink so as if the program had stored them. That keeps the division and the header out of ROM. Rejected: `SMPFILE` that looks for MP3 itself, as raw samples may start with any bytes.
- **The file is consumed even when it is refused.** `Take` frees the handle before the scan. WAVPLAY's error path closes the handle again, which is harmless. `Take` returns an `io.ReadSeekCloser`, since the scan starts at 0 and then goes back; `*os.File` is one already.
- **WAVPLAY keeps its name and address.** When the first four bytes are not `RIFF`, it stores the handle and command 4 and returns C=0, or goes the `EINVAL` way. About 20 bytes, at `$F7A5` after its body or at `$EA1C` after its helpers. A file of fewer than 12 bytes stays `EINVAL`. Rejected: an MP3PLAY entry, which makes each program choose by name.
- **48,000 Hz is allowed for MP3**, as it is a common rate for it and its period, 5,456, fits. The WAV limit stays.
- **Hardware: the bridge microcontroller decodes.** It holds the file and already keeps the queue full; decoding takes some 30 KB of its RAM, and the card is read at 40 KB/s at most instead of 176. The link to the FPGA carries up to 192 KB/s. The part must be fast enough to decode in real time, or a decoder chip sits beside it. There the playing bit ends with the decoder's last sample, with no scan needed.
- **Steam is timed by `TMRCNT`.** The timer counts ticks from cycles, missed ones too, and the recording plays by the same cycles. `xmas` keeps the count from just after `k_wavplay` and subtracts it. Rejected: a table fitted to mcc's build, which would be wrong for cc65's, and would drift again with any change to the scene or the compiler, or with Santa's random flights.
- **The table moves by 3 ticks**, for the MP3's delay.
- **`whistle.wav` is removed** once nothing uses it. The WAV tests make their own files.

## Risks / Trade-offs

- [go-mp3 uses floating point, and Go may fuse operations on arm64 but not amd64, so recordings can differ in the last bit between computers] → Tests compare two runs, pitch and length, and pin no hash of decoded sound. The hashes of ADRs 0121 and 0122 stay.
- [Decoding happens in the renderer, 16 KB at a time] → About 0.25% of real time as measured; the sound benchmark gets an MP3 case.
- [go-mp3 lists oto v2 for its example] → Only `go.mod`/`go.sum` lines at most; nothing of it is compiled in.
- [The train still goes by frames, so in mcc's build it reaches the left edge about 3 s later than in cc65's] → As it is today; the steam is drawn wherever the train is. Left alone, as moving it by time would make it jump.
- [Go has no MP3 encoder, so tests cannot make files] → Tones of about a second made with ffmpeg are committed in `testdata`, with the commands that made them. Tests do not need ffmpeg.
