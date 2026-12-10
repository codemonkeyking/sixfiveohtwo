package rom_test

import (
	"strings"
	"testing"

	"github.com/codemonkeyking/sixtyfiveohtwo/rom"
)

func TestEmbedsFirmware(t *testing.T) {
	kernal, err := rom.Kernal()
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(kernal, "CHROUT") && !strings.Contains(kernal, "$FFD2") && !strings.Contains(strings.ToUpper(kernal), "FFD2") {
		if len(kernal) < 100 {
			t.Fatalf("kernal too small %d", len(kernal))
		}
	}
	monitor, err := rom.Monitor()
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(monitor, "$F000") && !strings.Contains(monitor, "F000") {
		if len(monitor) < 100 {
			t.Fatalf("monitor too small %d", len(monitor))
		}
	}
}
