# 122. The sound device plays .wav files by itself

Date: 2026-12-22

## Status

Accepted. Extends ADR 0121.

## Context

The sound device of [ADR 0121](0121-c64-like-sound.md) makes every sound from three voices, so a program could not play a recording. The file device moves at most 256 bytes a command ([ADR 0099](0099-file-device.md)), and 16-bit stereo at 44,100 Hz is 176,400 bytes a second. A first plan had the program top up a queue many times a second. That ties the sound to the program's frame rate and gets in the way of animations, so it was dropped before it was built.

## Decision

- **A program hands an open file to the sound device, which plays it to its end.** `SMPFILE` stored to `SMPCMD` takes the file from its handle, which is free at once. From then on the program does nothing, and the file costs it no cycles, interrupt, timer or memory. Rejected: feeding by the program; a ROM interrupt handler that feeds, which takes the only timer and adds cycles to animations; and loading the whole file into a bank, which limits its length.
- **Registers at `$0940`–`$094F`**, a slot after the shared sound registers: `SMPCTL`, `SMPVOL`, `SMPPER`, `SMPPTR`, `SMPLEN`, `SMPCMD`, `SMPLEFT`, `SMPHND` and `SMPSIZE`. `SMPBUSY`, bit 7 of `SMPCTL`, tells when a sound is over.
- **Blocks from main memory** go into the same 8,192-byte queue with `SMPPUT`, for sounds a program makes itself. A file has the queue to itself.
- **A period in 1/256 of a cycle.** In whole cycles 44,100 Hz would be 15 cents off. 16 bits reach down to 3,997 Hz.
- **One timeline for the computer and the renderer.** `sound.Timeline` works out what is over from cycles alone, so `SMPBUSY` and `SMPLEFT` are right when nobody listens. The length of a file is fixed when it is taken. The renderer reads the file as it goes.
- **Level 15 is the whole output range**, so a file plays as loud as it was recorded; 4 is about as loud as a voice. Samples follow the volume and the room, and `SNDFLT` bit 3 sends them through the filter. Levels between two samples lie on a straight line.
- **The kernal reads the header.** `WAVPLAY` `$EA73` takes PCM of 8 or 16 bits, mono or stereo, at 4,000 to 44,100 Hz and gives `EINVAL` for the rest. `WAVSTOP` `$EA76` ends a file early. `/bin/play` and the C calls `k_wavplay` and `k_wavstop` use them.
- **UDIV is fixed for divisors of `$8000` and up.** It dropped the 17th bit of the remainder, so 261,888,000 / 44,100 gave 4,416 and not 5,938.

## Consequences

- The sound stops when its program ends, as voices do, so `play` waits for the end. It pauses while a program waits in RDKEY, because cycles stop there.
- WAVPLAY uses `IOBUF` until it returns, and must not be called from an interrupt handler.
- 360 bytes of ROM are used (888 free), most of them the hole at `$F69F` after the monitor.
- Programs that use none of this sound as they did: the pinned recording of ADR 0121 has not changed.
- In hardware the bridge microcontroller must send up to 176 KB a second from the SD card to the FPGA, and the queue needs 8 KB of RAM.
- 24-bit, floating-point, compressed and `WAVE_FORMAT_EXTENSIBLE` files, and rates above 44,100 Hz, have to be converted on the host.
