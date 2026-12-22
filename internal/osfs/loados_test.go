package osfs_test

import (
	"strings"
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
	"github.com/codemonkeyking/sixfiveohtwo/internal/osfs"
)

func TestLoadRefusesOSMemory(t *testing.T) {
	f, _ := mount(t, map[string]string{
		"zp.asm":    "* = $00A0\nRTS\n",
		"line.asm":  "* = $0200\nRTS\n",
		"edge.asm":  "* = $07FE\n.byte 1,2\n",
		"zp.bin":    string([]byte{0x93, 0x00, 0x60}),
		"wrap.bin":  string([]byte{0xfe, 0x07, 1, 2}),
		"ok.asm":    "* = $0A00\nRTS\n",
		"ok.bin":    string([]byte{0x00, 0x0a, 0x60}),
		"under.asm": "* = $0A00\nRTS\n",
	})
	for _, name := range []string{"/zp.asm", "/line.asm", "/edge.asm", "/zp.bin", "/wrap.bin"} {
		c := cpu.New()
		before := c.Memory
		_, e, msg := f.Load(c, name)
		if e != osfs.ENOEXEC || !strings.HasPrefix(msg, "writes OS memory at $") {
			t.Fatalf("%s: %v %q", name, e, msg)
		}
		if c.Memory != before {
			t.Fatalf("%s: memory changed", name)
		}
	}
	for _, name := range []string{"/ok.asm", "/ok.bin"} {
		if _, e, msg := f.Load(cpu.New(), name); e != osfs.OK {
			t.Fatalf("%s: %v %q", name, e, msg)
		}
	}
}
