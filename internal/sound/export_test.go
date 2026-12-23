package sound

import "io"

// Decoded is an MP3 whose decoder is dec.
func Decoded(dec io.Reader, file io.ReadSeekCloser) *MP3 { return &MP3{decoder: dec, file: file} }
