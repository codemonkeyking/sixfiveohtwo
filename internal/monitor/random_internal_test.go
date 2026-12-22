package monitor

import (
	"io"
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/computer"
	"github.com/codemonkeyking/sixfiveohtwo/internal/osfs"
)

func TestRandomByteRunsRNDAndKeepsState(t *testing.T) {
	fsys, err := osfs.Open(t.TempDir())
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() { _ = fsys.Close() })
	m, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	Attach(m.CPU, io.Discard, WithFS(fsys), WithPort(m))
	if fsys.Random == nil {
		t.Fatal("Random hook not wired")
	}
	c := m.CPU
	c.A, c.X, c.Y, c.PC, c.C, c.Z = 0x11, 0x22, 0x33, 0x4321, true, true
	seen := map[byte]bool{}
	for range 16 {
		seen[fsys.Random()] = true
	}
	if len(seen) < 2 {
		t.Fatalf("RND gave %d distinct bytes in 16 calls", len(seen))
	}
	if c.A != 0x11 || c.X != 0x22 || c.Y != 0x33 || c.PC != 0x4321 || !c.C || !c.Z {
		t.Fatalf("state changed: A=%02X X=%02X Y=%02X PC=%04X C=%v Z=%v", c.A, c.X, c.Y, c.PC, c.C, c.Z)
	}
}
