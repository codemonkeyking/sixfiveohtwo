package cc_test

import (
	"bytes"
	"os"
	"path/filepath"
	"slices"
	"strings"
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/assemble"
	"github.com/codemonkeyking/sixfiveohtwo/internal/computer"
	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
)

// The song file is what its source assembles to (ADR 0131).
func TestSongFileMatchesItsSource(t *testing.T) {
	dir := filepath.Join("..", "..", "examples", "lib", "carols")
	source, err := os.ReadFile(filepath.Join(dir, "songs.asm"))
	if err != nil {
		t.Fatal(err)
	}
	file, err := os.ReadFile(filepath.Join(dir, "songs"))
	if err != nil {
		t.Fatal(err)
	}
	c := cpu.New()
	if _, err := assemble.Assemble(c, string(source)); err != nil {
		t.Fatal(err)
	}
	if n := len(file) - 2; file[0] != 0 || file[1] != 0 || !bytes.Equal(file[2:], c.Memory[:n]) || !bytes.Equal(c.Memory[n:n+256], make([]byte, 256)) {
		t.Fatal("songs is not what songs.asm says: enter asm lib/carols/songs.asm in the shell")
	}
}

func TestCarolsWithoutTheSongs(t *testing.T) {
	s := startShowAt(t, "carols.c", evening, func(s *show) { s.setDisc(&disc{noSongs: true}) })
	for s.frame(t) {
		t.Fatal("a frame without a song")
	}
	if text := string(s.Text()[0x0400:0x0b80]); !strings.Contains(text, "carols: cannot read the songs") {
		t.Fatalf("%q", text)
	}
}

// Without the songs the tree is silent, and the show still ends.
func TestXmasWithoutTheSongs(t *testing.T) {
	t.Parallel()
	s := startShowAt(t, "xmas.c", evening, func(s *show) { s.setDisc(&disc{noSongs: true}) })
	for frames := 0; s.frame(t); frames++ {
		if frames > 60*90 {
			t.Fatal("it goes on")
		}
	}
	if s.ear.On[0] || len(s.ear.Notes[0]) != 0 {
		t.Fatal("music from nowhere")
	}
}

// The build that cc makes keeps the opening and the curtain in its image (ADR
// 0131). It plays the whole show like the cc65 build: the same notes, and the
// curtain comes down at the end.
func TestXmasPagedPlaysTheWholeShow(t *testing.T) {
	t.Parallel()
	src, err := filepath.Abs(filepath.Join("..", "..", "examples", "bin", "xmas.c"))
	if err != nil {
		t.Fatal(err)
	}
	image := native(t, src)
	size := int(image[4]) | int(image[5])<<8
	if image[0] != 0xff || image[1] != 0xff || image[8+size] < 2 {
		t.Fatalf("no segments: % X", image[:9])
	}
	t.Logf("%d of %d bytes stay in memory", size, len(image))
	host, own := startShow(t, "xmas.c"), startImage(t, image, evening)
	for host.frame(t) {
		continue
	}
	shut := false
	for own.frame(t) {
		if len(own.ear.Notes[0]) > 0 && !own.ear.On[0] && isCurtain(own.Bank(computer.Hires1)[0]) {
			shut = !slices.ContainsFunc(own.Bank(computer.Hires1)[:320*200], func(v byte) bool { return !isCurtain(v) })
		}
	}
	if !shut {
		t.Error("the curtain is not down at the end")
	}
	if slices.ContainsFunc(own.disc.open[:], func(r *bytes.Reader) bool { return r != nil }) {
		t.Error("a file is still open")
	}
	for v := range 3 {
		a, b := host.ear.Notes[v], own.ear.Notes[v]
		if len(a) == 0 || len(a) != len(b) {
			t.Fatalf("voice %d: %d notes from cc65, %d from mcc", v+1, len(a), len(b))
		}
		for i := range a {
			if a[i].Period != b[i].Period {
				t.Fatalf("voice %d note %d differs", v+1, i)
			}
		}
	}
}
