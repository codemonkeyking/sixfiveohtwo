package video

const (
	ModeText   = 0
	ModeBitmap = 1
	Width      = 320
	Height     = 200
	BitmapBase = 0x2000
	BitmapEnd  = 0x3f3f
)

type Video struct {
	Mode int
}

func New() *Video {
	return &Video{Mode: ModeText}
}

func (v *Video) SetMode(mode int) {
	v.Mode = mode
}
