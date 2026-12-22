package assemble_test

import (
	"strings"
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/assemble"
	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
)

const twoSegments = `* = $0A00
  JSR first
.overlay 0
first:
  LDA #$01
  RTS
.overlay 1
second:
  LDA #$02
  JMP first
.overlay
  RTS
`

func TestOverlaySegmentsShareTheWindow(t *testing.T) {
	c := cpu.New()
	_, segs, err := assemble.AssembleOverlays(c, twoSegments, "", "", nil)
	if err != nil {
		t.Fatal(err)
	}
	if len(segs) != 2 || segs[0].N != 0 || segs[1].N != 1 {
		t.Fatalf("segments %+v", segs)
	}
	// first is at the window, and so is second; the jump in segment 1 goes to first
	if want := []byte{0xa9, 0x01, 0x60}; string(segs[0].Bytes) != string(want) {
		t.Fatalf("segment 0 % X", segs[0].Bytes)
	}
	hi := byte(assemble.OverlayBase >> 8)
	if want := []byte{0xa9, 0x02, 0x4c, 0x00, hi}; string(segs[1].Bytes) != string(want) {
		t.Fatalf("segment 1 % X", segs[1].Bytes)
	}
	// main memory holds the call and the RTS after the sections, not the segments
	if c.Memory[0x0A00] != 0x20 || c.Memory[0x0A01] != 0x00 || c.Memory[0x0A02] != hi || c.Memory[0x0A03] != 0x60 {
		t.Fatalf("main % X", c.Memory[0x0A00:0x0A04])
	}
	if c.Memory[assemble.OverlayBase] != 0 {
		t.Fatalf("window written: %02X", c.Memory[assemble.OverlayBase])
	}
}

func TestOverlayResumesASegment(t *testing.T) {
	c := cpu.New()
	src := ".overlay 0\n  NOP\n.overlay 1\n  CLC\n.overlay 0\n  SEC\n"
	_, segs, err := assemble.AssembleOverlays(c, "* = $0A00\n"+src, "", "", nil)
	if err != nil {
		t.Fatal(err)
	}
	if string(segs[0].Bytes) != string([]byte{0xea, 0x38}) || string(segs[1].Bytes) != string([]byte{0x18}) {
		t.Fatalf("% X / % X", segs[0].Bytes, segs[1].Bytes)
	}
}

func TestOverlayTooLarge(t *testing.T) {
	c := cpu.New()
	before := c.Memory
	src := "* = $0A00\n  NOP\n.overlay 0\n" + strings.Repeat("  .byte 1\n", assemble.OverlaySize+1)
	_, segs, err := assemble.AssembleOverlays(c, src, "", "", nil)
	if err == nil || !strings.Contains(err.Error(), "overlay 0 exceeds the window") {
		t.Fatalf("err %v", err)
	}
	if segs != nil || c.Memory != before {
		t.Fatal("memory or segments changed")
	}
}

func TestOverlayNeedsALoader(t *testing.T) {
	c := cpu.New()
	before := c.Memory
	if _, err := assemble.Assemble(c, "* = $0A00\n.overlay 0\n  NOP\n"); err == nil || !strings.Contains(err.Error(), "need the OS loader") {
		t.Fatalf("err %v", err)
	}
	if c.Memory != before {
		t.Fatal("memory changed")
	}
}

func TestOverlayRefusesAProgramThatPassesTheWindow(t *testing.T) {
	c := cpu.New()
	src := "* = $87FE\n  NOP\n  NOP\n  NOP\n.overlay 0\n  NOP\n"
	_, _, err := assemble.AssembleOverlays(c, src, "", "", nil)
	if err == nil || !strings.Contains(err.Error(), "passes the overlay window") {
		t.Fatalf("err %v", err)
	}
}
