package display_test

import (
	"bytes"
	"strings"
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
	"github.com/codemonkeyking/sixfiveohtwo/internal/display"
	"github.com/codemonkeyking/sixfiveohtwo/internal/text"
)

func TestGlyphStoreDirtiesAndPaints(t *testing.T) {
	c := cpu.New()
	text.InitPalette(c)
	var out bytes.Buffer
	dev := display.NewDevice(c, &out)
	cpu.Store(c, 0x0400, 'A')
	dev.Flush()
	got := out.String()
	if !strings.Contains(got, "\x1b[H") || !strings.Contains(got, "A") {
		t.Fatalf("%q", got)
	}
	if strings.Contains(got, "\x1b[2J") {
		t.Fatalf("erase-display %q", got)
	}
	out.Reset()
	dev.Flush()
	if out.Len() != 0 {
		t.Fatalf("second flush %q", out.String())
	}
}

func TestZeroPageDoesNotDirty(t *testing.T) {
	c := cpu.New()
	text.InitPalette(c)
	var out bytes.Buffer
	dev := display.NewDevice(c, &out)
	cpu.Store(c, 0x0000, 'Z')
	dev.Flush()
	if out.Len() != 0 {
		t.Fatalf("zero page painted %q", out.String())
	}
}
