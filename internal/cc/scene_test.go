package cc_test

import (
	"bytes"
	"os"
	"path/filepath"
	"strings"
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/computer"
)

// The scene file is what its program draws, with either compiler (ADR 0132).
func TestSceneFileMatchesItsProgram(t *testing.T) {
	t.Parallel()
	dir := filepath.Join("..", "..", "examples", "lib", "xmas")
	src, err := filepath.Abs(filepath.Join(dir, "scene.c"))
	if err != nil {
		t.Fatal(err)
	}
	want, err := os.ReadFile(filepath.Join(dir, "scene"))
	if err != nil {
		t.Fatal(err)
	}
	for _, compiler := range []string{"cc65", "mcc"} {
		t.Run(compiler, func(t *testing.T) {
			t.Parallel()
			w := workshop(t, src)
			if compiler == "mcc" {
				for _, line := range []string{"cpp bin/prog.c > prog.i", "mcc prog.i", "asm prog.asm"} {
					w.enter(line)
				}
				w.image(t)
			} else {
				image, err := toolchain(t).Compile(src)
				if err != nil {
					t.Fatal(err)
				}
				if err := os.WriteFile(filepath.Join(w.root, "prog"), image, 0o644); err != nil {
					t.Fatal(err)
				}
			}
			start := w.m.CPU.Cycles
			w.wants(t, "./prog", "scene: done\n")
			t.Logf("%.1f s to draw and write it", float64(w.m.CPU.Cycles-start)/hz)
			got, err := os.ReadFile(filepath.Join(w.root, sceneFile))
			if err != nil {
				t.Fatal(err)
			}
			if !bytes.Equal(got, want) {
				t.Fatalf("scene (%d bytes) is not what scene.c draws (%d): enter ./lib/xmas/scene.c in the shell", len(want), len(got))
			}
		})
	}
}

// The curtain opens soon after the start, whoever compiled the program.
func TestXmasStartsSoon(t *testing.T) {
	t.Parallel()
	bothBuilds(t, func(t *testing.T, image []byte) {
		s := startImage(t, image, evening)
		for s.result.Stop != "brk" {
			s.frame(t)
		}
		shown := float64(s.CPU.Cycles-s.start) / hz
		s.ready(t)
		ready := float64(s.CPU.Cycles-s.start) / hz
		t.Logf("the curtain shows after %.2f s and may lift after %.2f s", shown, ready)
		if shown > 0.5 || ready > 2.5 {
			t.Error("too late")
		}
	}, "..", "..", "examples", "bin", "xmas.c")
}

func TestXmasWithoutTheScene(t *testing.T) {
	t.Parallel()
	whole, err := os.ReadFile(filepath.Join("..", "..", "examples", sceneFile))
	if err != nil {
		t.Fatal(err)
	}
	for name, scene := range map[string][]byte{"none": nil, "a short hem": whole[:5000], "a short page": whole[:40000], "short rods": whole[:len(whole)-1]} {
		s := startShowAt(t, "xmas.c", evening, func(s *show) { s.setDisc(&disc{scene: scene, badScene: true}) })
		for range 100 {
			if !s.frame(t) {
				break
			}
		}
		if text := string(s.Text()[0x0400:0x0b80]); s.result.Stop != "rts" && s.result.Stop != "halt" || !strings.Contains(text, "xmas: cannot read the scene") || s.CPU.Memory[0x28] != 0 {
			t.Errorf("%s: %s, VIDMOD %d", name, s.result.Stop, s.CPU.Memory[0x28])
		}
		if s.Bank(computer.Hires1) == nil || s.ear.On[0] {
			t.Errorf("%s: music", name)
		}
	}
}
