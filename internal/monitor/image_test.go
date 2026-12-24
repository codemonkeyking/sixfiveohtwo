package monitor_test

import (
	"bytes"
	"fmt"
	"os"
	"strings"
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/monitor"
	"github.com/codemonkeyking/sixfiveohtwo/internal/osfs"
)

// ext builds an extended image (ADR 0108) by hand: load, length, entry, main,
// then segments of (number, bytes).
func ext(load int, main []byte, entry int, segs ...[]byte) string {
	b := []byte{0xff, 0xff, byte(load), byte(load >> 8), byte(len(main)), byte(len(main) >> 8), byte(entry), byte(entry >> 8)}
	b = append(b, main...)
	b = append(b, byte(len(segs)))
	for _, s := range segs {
		n, data := s[0], s[1:]
		b = append(b, n, byte(len(data)), byte(len(data)>>8))
		b = append(b, data...)
	}
	return string(b)
}

// snapshot is what a refused image must leave alone: program memory and the
// overlay banks.
type snapshot struct {
	main         [0xd000 - 0x0a00]byte
	bank2, bank3 [65536]byte
}

func (s *osSession) snap() *snapshot {
	var x snapshot
	copy(x.main[:], s.m.CPU.Memory[0x0a00:0xd000])
	x.bank2 = *s.m.Bank(2)
	x.bank3 = *s.m.Bank(3)
	return &x
}

func TestLoaderPlacesMainBytesAndSegments(t *testing.T) {
	main := []byte{0xa9, 0x2a, 0x60}
	s := newOS(t, map[string]string{
		"ov": ext(0x0a00, main, 0x0a00, []byte{0, 0x11, 0x22}, []byte{4, 0x33, 0x44, 0x55}, []byte{5, 0x66}),
	})
	if got := s.enter("mon ov"); !strings.HasSuffix(got, "mon ov\n$0A00\n* ") {
		t.Fatalf("mon ov %q", got)
	}
	if got := s.m.CPU.Memory[0x0a00:0x0a03]; string(got) != string(main) {
		t.Fatalf("main % X", got)
	}
	if b := s.m.Bank(3); b[0] != 0x11 || b[1] != 0x22 {
		t.Fatalf("bank 3 % X", b[0:2])
	}
	if b := s.m.Bank(2); b[0x8000] != 0x33 || b[0x8002] != 0x55 || b[0xc000] != 0x66 {
		t.Fatalf("bank 2 % X / %02X", b[0x8000:0x8003], b[0xc000])
	}
}

// Segments 6 to 31 stay in the file (ADR 0130), wherever they are in it.
func TestLoaderLeavesFileSegmentsInTheFile(t *testing.T) {
	long := append([]byte{6}, bytes.Repeat([]byte{0x77}, 0x4000)...)
	s := newOS(t, map[string]string{
		"ov": ext(0x0a00, []byte{0x60}, 0x0a00, long, []byte{0, 0x11, 0x22}, []byte{31, 0x33}, []byte{4, 0x44}),
	})
	want := s.snap()
	want.main[0] = 0x60
	want.bank3[0], want.bank3[1] = 0x11, 0x22
	want.bank2[0x8000] = 0x44
	if got := s.enter("mon ov"); !strings.HasSuffix(got, "mon ov\n$0A00\n* ") {
		t.Fatalf("mon ov %q", got)
	}
	got := s.snap()
	if got.bank2 != want.bank2 || got.bank3 != want.bank3 {
		t.Error("the loader wrote more than segments 0 and 4 to the banks")
	}
	// The shell's own region and what is above it change as it runs.
	if n := 0xbb00 - 0x0a00; !bytes.Equal(got.main[:n], want.main[:n]) {
		t.Error("the loader wrote more than the main bytes")
	}
}

func TestLoaderEntryNeedNotBeTheLoadAddress(t *testing.T) {
	s := newOS(t, map[string]string{"e": ext(0x0a00, []byte{0xea, 0xa9, 0x01, 0x60}, 0x0a01)})
	if got := s.enter("mon e"); !strings.HasSuffix(got, "$0A01\n* ") {
		t.Fatalf("entry %q", got)
	}
}

func TestLoaderPlainImagesOfEveryEdge(t *testing.T) {
	s := newOS(t, map[string]string{
		"top":   "\xff\xcf\x60",                             // last byte below ROM
		"short": "\x00\x0a",                                 // an address and nothing
		"one":   "\x00\x0a\x60",                             // the smallest image
		"wrap":  "\xff\xff\x60",                             // $FFFF is the extended marker, so a header follows
		"rom":   "\x00\xd0\x60",                             // the first ROM byte
		"span":  "\x00\xcf" + strings.Repeat("\x00", 0x101), // runs into ROM
		"os":    "\xff\x09\x01\x02",                         // starts in the I/O page
	})
	if got := s.enter("mon top"); !strings.HasSuffix(got, "$CFFF\n* ") || s.m.CPU.Memory[0xcfff] != 0x60 {
		t.Fatalf("top %q", got)
	}
	s.enter("X")
	if got := s.enter("mon one"); !strings.HasSuffix(got, "$0A00\n* ") {
		t.Fatalf("one %q", got)
	}
	s.enter("X")
	for name, want := range map[string]string{
		"short": "not an executable",
		"rom":   "writes firmware at $D000",
		"span":  "writes firmware at $D000",
		"os":    "writes OS memory at $09FF",
		"wrap":  "truncated image",
	} {
		before := s.snap()
		got := s.enter("mon " + name)
		if !strings.Contains(got, "mon: "+name+": "+want+"\n") {
			t.Fatalf("%s: %q, want %q", name, got, want)
		}
		if *s.snap() != *before {
			t.Fatalf("%s changed memory", name)
		}
	}
}

func TestLoaderRefusesBadSegments(t *testing.T) {
	s := newOS(t, map[string]string{
		"slot": ext(0x0a00, []byte{0x60}, 0x0a00, []byte{0, 0x11}, []byte{32, 0x22}),
		"fbig": "\xff\xff\x00\x0a\x01\x00\x00\x0a\x60\x01\x06\x01\x40", // a file segment of $4001 bytes
		"fcut": ext(0x0a00, []byte{0x60}, 0x0a00, []byte{0, 0x11}, []byte{6, 0x22, 0x33})[:17],
		"big":  "\xff\xff\x00\x0a\x01\x00\x00\x0a\x60\x01\x00\x01\x40", // segment 0 is $4001 bytes long
		"cut":  ext(0x0a00, []byte{0x60}, 0x0a00, []byte{0, 0x11, 0x22})[:14],
		"fw":   ext(0x0a00, []byte{0x60}, 0x0a00, []byte{1, 0x77}) + "",
		"ten":  ext(0x0a00, []byte{0x60}, 0x0a00, []byte{0, 0x11}, []byte{200, 0x22}),
	})
	for name, want := range map[string]string{
		"slot": "overlay 32 has no slot in the store",
		"fbig": "overlay 6 is larger than its slot",
		"fcut": "truncated image",
		"big":  "overlay 0 is larger than its slot",
		"cut":  "truncated image",
		"ten":  "overlay 200 has no slot in the store",
	} {
		before := s.snap()
		got := s.enter("mon " + name)
		if !strings.Contains(got, "mon: "+name+": "+want+"\n") {
			t.Fatalf("%s: %q, want %q", name, got, want)
		}
		if *s.snap() != *before {
			t.Fatalf("%s changed memory or banks", name)
		}
	}
}

func TestSourceWithOverlaysLoadsThroughTheLoader(t *testing.T) {
	s := newOS(t, map[string]string{
		"ov.asm": "* = $0A00\n  LDA #$2A\n  RTS\n.overlay 0\n  LDA #$11\n.overlay 3\n  LDA #$44\n",
		"fw.asm": "* = $0A00\n  RTS\n* = $F000\n  RTS\n.overlay 0\n  NOP\n",
	})
	if got := s.enter("mon ov.asm"); !strings.HasSuffix(got, "mon ov.asm\n$0A00\n* ") {
		t.Fatalf("mon ov.asm %q", got)
	}
	if m := s.m.CPU.Memory; m[0x0a00] != 0xa9 || m[0x0a01] != 0x2a || m[0x0a02] != 0x60 {
		t.Fatalf("main % X", m[0x0a00:0x0a03])
	}
	if s.m.Bank(3)[0] != 0xa9 || s.m.Bank(3)[1] != 0x11 || s.m.Bank(3)[0xc001] != 0x44 {
		t.Fatal("segments not placed")
	}
	s.enter("X")
	before := s.snap()
	if got := s.enter("mon fw.asm"); !strings.Contains(got, "mon: fw.asm: writes firmware at $F000\n") || *s.snap() != *before {
		t.Fatalf("fw %q", got)
	}
}

func TestBuiltImageIsReadThroughDevImage(t *testing.T) {
	f := osfs.BuildImage(0x0a00, []byte{1, 2}, 0x0a00, nil)
	if string(f) != "\x00\x0a\x01\x02" {
		t.Fatalf("plain % X", f)
	}
}

// The loader's slot table, osfs.OverlaySlot and the runtime's table in
// examples/lib/mcc/crt.asm must agree (ADR 0091, ADR 0108).
func TestOverlaySlotsAgreeAcrossLoaderRuntimeAndHost(t *testing.T) {
	crt, err := os.ReadFile("../../examples/lib/mcc/crt.asm")
	if err != nil {
		t.Fatal(err)
	}
	text := string(crt)
	for n := range 4 {
		bank, off, _ := osfs.OverlaySlot(n)
		s := newOS(t, map[string]string{"i": ext(0x0a00, []byte{0x60}, 0x0a00, []byte{byte(n), 0xa5})})
		if got := s.enter("mon i"); !strings.HasSuffix(got, "$0A00\n* ") {
			t.Fatalf("slot %d: %q", n, got)
		}
		if s.m.Bank(bank)[off] != 0xa5 {
			t.Fatalf("slot %d is not at bank %d offset $%04X", n, bank, off)
		}
		if want := fmt.Sprintf("$%02X", off>>8); !strings.Contains(text, want) {
			t.Fatalf("crt.asm has no %s for slot %d", want, n)
		}
	}
}

func TestMonLoadSetsTheTitle(t *testing.T) {
	var titles []string
	s := newOS(t, map[string]string{"hi.asm": "* = $0A00\n  RTS\n"}, monitor.WithTitle(func(name string) { titles = append(titles, name) }))
	s.enter("mon hi.asm")
	if len(titles) == 0 || titles[len(titles)-1] != "hi" {
		t.Fatalf("titles %v", titles)
	}
}

func TestLoaderRefusesTheShellRegion(t *testing.T) {
	s := newOS(t, map[string]string{
		"inside": ext(0xbb00, []byte{0x60}, 0xbb00),
		"tail":   ext(0xbaff, []byte{0x60, 0x60}, 0xbaff),
		"below":  ext(0xbaff, []byte{0x60}, 0xbaff),
	})
	for name, want := range map[string]string{
		"inside": "writes shell memory at $BB00",
		"tail":   "writes shell memory at $BB00",
	} {
		before := s.snap()
		if got := s.enter("mon " + name); !strings.Contains(got, "mon: "+name+": "+want+"\n") {
			t.Fatalf("%s: %q", name, got)
		}
		if *s.snap() != *before {
			t.Fatalf("%s changed memory", name)
		}
	}
	if got := s.enter("mon below"); !strings.HasSuffix(got, "$BAFF\n* ") {
		t.Fatalf("below %q", got)
	}
}
