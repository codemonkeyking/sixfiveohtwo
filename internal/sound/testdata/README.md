# MP3 test files

Go has no MP3 encoder, so these are made once with ffmpeg and committed (ADR 0126). Tests do not need ffmpeg. Each holds a 1,000 Hz sine at half of full scale for a second. An encoder adds some silence at both ends.

```sh
tone() { # name rate, then the encoder's options
  name=$1 rate=$2; shift 2
  ffmpeg -y -f lavfi -i "sine=frequency=1000:sample_rate=$rate:duration=1,volume=4$channels" \
    -map_metadata -1 -fflags +bitexact -flags:a +bitexact "$@" $name
}
for r in 16000 22050 24000 32000 44100 48000; do
  tone mono$r.mp3 $r -ac 1 -b:a 48k -id3v2_version 0 -write_xing 0
done
# With -ac 2 ffmpeg would make them 3 dB quieter.
channels=",pan=stereo|c0=c0|c1=c0"
tone stereo44100.mp3 44100 -b:a 64k -id3v2_version 0 -write_xing 0
tone stereo22050.mp3 22050 -b:a 48k -id3v2_version 0 -write_xing 0
channels=
# Refused: MPEG-2.5 and Layer II.
tone mono11025.mp3 11025 -ac 1 -b:a 32k -id3v2_version 0 -write_xing 0
tone layer2.mp3 44100 -ac 1 -b:a 64k -c:a mp2 -f mp2

# Variable bit rate: noise joins the tone halfway. It has an empty ID3v2 tag.
ffmpeg -y -f lavfi -i "sine=frequency=1000:sample_rate=44100:duration=1,volume=4" \
  -f lavfi -i "anoisesrc=r=44100:d=1:seed=1:a=0.02" \
  -filter_complex "[1]volume='if(gt(t,0.5),1,0)':eval=frame[n];[0][n]amix=2:normalize=0" \
  -map_metadata -1 -fflags +bitexact -ac 1 -q:a 4 vbr44100.mp3

# An ID3v2 tag with a title and a picture, and an ID3v1 tag at the end.
ffmpeg -y -f lavfi -i color=red:s=16x16:d=0.1 -frames:v 1 red.png
ffmpeg -y -f lavfi -i "sine=frequency=1000:sample_rate=44100:duration=1,volume=4" -i red.png \
  -map 0 -map 1 -c:v copy -ac 1 -b:a 48k -metadata title=tone \
  -id3v2_version 3 -write_id3v1 1 -fflags +bitexact tags44100.mp3

# Sound at every frequency, with padded frames, and what ffmpeg decodes it to.
ffmpeg -y -f lavfi -i "anoisesrc=r=22050:d=0.6:seed=1:a=0.3:c=pink" \
  -map_metadata -1 -fflags +bitexact -flags:a +bitexact -ac 1 -b:a 80k \
  -id3v2_version 0 -write_xing 0 noise22050.mp3
ffmpeg -y -i noise22050.mp3 -f s16le noise22050.pcm

# Left and right that differ by a tone, coded as their sum and difference
# (ADR 0136).
ffmpeg -y -f lavfi -i "anoisesrc=r=44100:d=0.4:seed=1:a=0.3:c=pink" \
  -f lavfi -i "sine=frequency=700:sample_rate=44100:duration=0.4,volume=0.3" \
  -filter_complex "[0]asplit[a][b];[1]asplit[c][d];[a][c]amix=2:normalize=0[l];\
[d]volume=-1[e];[b][e]amix=2:normalize=0[r];[l][r]amerge=inputs=2" \
  -map_metadata -1 -fflags +bitexact -flags:a +bitexact -b:a 96k \
  -id3v2_version 0 -write_xing 0 wide44100.mp3
ffmpeg -y -i wide44100.mp3 -f s16le wide44100.pcm
```
