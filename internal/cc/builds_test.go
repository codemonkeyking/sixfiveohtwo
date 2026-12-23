package cc_test

import (
	"os"
	"path/filepath"
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/computer"
)

// The two builds of a program draw the same screen on every frame, given the
// same keys (ADR 0123).
func TestBothBuildsDrawTheSame(t *testing.T) {
	t.Parallel()
	for _, p := range []struct {
		name   string
		frames int
		keys   map[int]byte
	}{
		{"snake.c", 120, map[int]byte{2: 'd', 20: 's', 32: 'a', 60: 'w', 76: 'd', 118: 'q'}},
		{"clock.c", 4, nil},
		{"cplot.c", 12, map[int]byte{10: 'q'}},
		{"swarm.c", 400, volley(400)},
	} {
		t.Run(p.name, func(t *testing.T) {
			t.Parallel()
			src, err := filepath.Abs(filepath.Join("..", "..", "examples", "bin", p.name))
			if err != nil {
				t.Fatal(err)
			}
			host, own := startShow(t, p.name), startImage(t, native(t, src), evening)
			for i := range p.frames {
				for page, same := range map[string]bool{
					"text":  *host.Text() == *own.Text(),
					"hires": *host.Bank(computer.Hires1) == *own.Bank(computer.Hires1),
					"mode":  host.CPU.Memory[0x28] == own.CPU.Memory[0x28],
				} {
					if !same {
						t.Fatalf("frame %d: the %s pages differ", i, page)
					}
				}
				for _, s := range []*show{host, own} {
					if k := p.keys[i]; k != 0 {
						s.CPU.Memory[0x27] = k | 0x80
					}
				}
				a, b := host.frame(t), own.frame(t)
				if a != b {
					t.Fatalf("frame %d: cc65 goes on %v, mcc %v", i, a, b)
				}
				if !a {
					return
				}
			}
			t.Logf("frame time: cc65 %d, mcc %d cycles", (uint64(host.CPU.Cycles)-host.start)/uint64(p.frames), (uint64(own.CPU.Cycles)-own.start)/uint64(p.frames))
		})
	}
}

// The Christmas scene from mcc shows what the one from cc65 does, frame for
// frame, and keeps its pace: it loses no more than a tick in 50 (ADR 0125).
func TestXmasBuiltByMcc(t *testing.T) {
	t.Parallel()
	src, err := filepath.Abs(filepath.Join("..", "..", "examples", "bin", "xmas.c"))
	if err != nil {
		t.Fatal(err)
	}
	host, own := startShow(t, "xmas.c"), startImage(t, native(t, src), evening)
	host.ready(t)
	own.ready(t)
	hostStart, ownStart := host.CPU.Cycles, own.CPU.Cycles
	const frames = 1500 // the curtain, the train, its smoke and steam, and Santa
	for i := range frames {
		if *host.Bank(computer.Hires1) != *own.Bank(computer.Hires1) {
			t.Fatalf("frame %d differs", i)
		}
		if !host.frame(t) || !own.frame(t) {
			t.Fatalf("ended at frame %d", i)
		}
	}
	a, b := host.CPU.Cycles-hostStart, own.CPU.Cycles-ownStart
	t.Logf("%d frames took %d ticks from cc65 and %d from mcc", frames, a/jiffy, b/jiffy)
	if b > a+a/50 {
		t.Errorf("%d cycles, where the cc65 build takes %d", b, a)
	}
	quitsFrom(t, own)
}

// volley starts a game and shoots, first left and then right.
func volley(frames int) map[int]byte {
	keys := map[int]byte{1: 'x', 10: 'a', 60: 'd', 150: 'a', 260: 'd', frames - 2: 'q'}
	for i := 2; i < frames-2; i++ {
		if keys[i] == 0 {
			keys[i] = ' '
		}
	}
	return keys
}

// Every C example builds inside the machine with cpp, mcc and asm.
func TestEveryExampleBuildsWithMcc(t *testing.T) {
	t.Parallel()
	except := map[string]string{
		"mcc.c": "needs cc -overlay, which features/native-build.feature runs",
	}
	built := 0
	for _, dir := range []string{"", "bin", "mcc"} {
		found, err := filepath.Glob(filepath.Join("..", "..", "examples", dir, "*.c"))
		if err != nil || len(found) == 0 {
			t.Fatalf("%q: %v %v", dir, found, err)
		}
		for _, src := range found {
			if dir == "bin" && except[filepath.Base(src)] != "" {
				continue
			}
			built++
			t.Run(filepath.Join(dir, filepath.Base(src)), func(t *testing.T) {
				t.Parallel()
				info, err := os.Stat(src)
				if err != nil {
					t.Fatal(err)
				}
				t.Logf("%d bytes from %d of C", len(native(t, src)), info.Size())
			})
		}
	}
	if built < 28 {
		t.Fatalf("%d examples", built)
	}
}
