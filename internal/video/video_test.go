package video_test

import (
	"testing"

	"github.com/codemonkeyking/sixtyfiveohtwo/internal/video"
)

func TestContract(t *testing.T) {
	if video.Width != 320 || video.Height != 200 {
		t.Fatal("size")
	}
	if video.BitmapBase != 0x2000 || video.BitmapEnd != 0x3f3f {
		t.Fatal("plane")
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
