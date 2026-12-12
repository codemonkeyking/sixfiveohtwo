package video_test

import (
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/video"
)

func TestContract(t *testing.T) {
	if video.Width != 320 || video.Height != 200 {
		t.Fatal("size")
	}
	if video.WindowBase != 0x2000 || video.WindowLast != 0x9fff {
		t.Fatal("window")
	}
	if video.PixelBytes != 64000 {
		t.Fatal("pixels")
	}
	v := video.New()
	if v.Mode != video.ModeText {
		t.Fatal("default")
	}
	v.SetMode(video.ModeBitmap)
	if v.Mode != video.ModeBitmap {
		t.Fatal("bitmap")
	}
}
