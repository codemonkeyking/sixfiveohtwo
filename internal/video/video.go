package video

const (
	ModeText   = 0
	ModeBitmap = 1
	Width      = 320
	Height     = 200
	PixelBytes = 64000
	PageBytes  = 32768
	WindowBase = 0x2000
	WindowLast = 0x9fff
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
