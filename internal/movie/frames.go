// Package movie records a run as an MP4 file (ADR 0117). The sound samples
// are the video's clock, so the picture cannot drift from the sound.
package movie

import (
	"image"
	"io"

	"github.com/codemonkeyking/sixfiveohtwo/internal/sound"
)

const (
	// Rate is the frames in a second.
	Rate = 60
	// SamplesPerFrame is the sound that one frame lasts for.
	SamplesPerFrame = sound.Rate / Rate

	// Width and Height are the size of a frame handed to the encoder, which
	// doubles it both ways.
	Width  = 640
	Height = 400

	frameBytes = Width * Height * 4
)

// frames writes raw RGBA frames as the samples go by. A frame shows the
// picture held when its first sample arrives.
type frames struct {
	w       io.Writer
	picture []byte
	left    int // samples still to come for the last frame written
}

func newFrames(w io.Writer) *frames {
	f := &frames{w: w, picture: make([]byte, frameBytes)}
	f.clear()
	return f
}

// clear makes the picture opaque black.
func (f *frames) clear() {
	clear(f.picture)
	for i := 3; i < len(f.picture); i += 4 {
		f.picture[i] = 0xff
	}
}

// show holds img for the frames to come, centered between black bars when
// it is lower than a frame.
func (f *frames) show(img *image.RGBA) {
	size := img.Bounds().Size()
	if size.Y < Height {
		f.clear()
	}
	top := (Height - size.Y) / 2
	for y := range size.Y {
		copy(f.picture[(top+y)*Width*4:], img.Pix[y*img.Stride:][:size.X*4])
	}
}

// advance writes the frames that start within the next n samples.
func (f *frames) advance(n int) error {
	for n > f.left {
		n -= f.left
		if _, err := f.w.Write(f.picture); err != nil {
			return err
		}
		f.left = SamplesPerFrame
	}
	f.left -= n
	return nil
}

// finish adds one frame of the last picture. It returns the silent samples
// that make the sound as long as the frames.
func (f *frames) finish() (int, error) {
	pad := f.left + SamplesPerFrame
	return pad, f.advance(pad)
}
