package monitor

import (
	"io"
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/computer"
	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
	"github.com/codemonkeyking/sixfiveohtwo/internal/osfs"
)

// ROM calls the host makes mid-program must not run the program's handler,
// and a restore of the operator's state must keep the IRQ line.
func TestHostCallsMaskTheIRQ(t *testing.T) {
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
	c := m.CPU
	copy(c.Memory[0x0300:], []byte{0xe6, 0x80, 0x8d, 0x91, 0x08, 0x40}) // INC $80, ack, RTI
	for _, s := range [][2]byte{{0x98, 0x00}, {0x99, 0x03}, {0x92, 0x01}, {0x90, 0x03}} {
		cpu.Store(c, 0x0800|uint16(s[0]), s[1])
	}
	c.Cycles += 10
	c.I = false
	fsys.Random()
	fsys.Screen('x')
	if c.Memory[0x80] != 0 || c.I {
		t.Fatalf("handler ran %d times, I=%v", c.Memory[0x80], c.I)
	}
	restore(c, snapshot(cpu.New()))
	if c.IRQ == nil {
		t.Fatal("restore dropped the IRQ line")
	}
}
