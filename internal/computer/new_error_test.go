package computer

import (
	"io"
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
)

func TestNewErrors(t *testing.T) {
	origK, origM, origA := kernalSource, monitorSource, assembleMem
	t.Cleanup(func() {
		kernalSource, monitorSource, assembleMem = origK, origM, origA
	})
	kernalSource = func() (string, error) { return "", io.EOF }
	if _, err := New(); err == nil {
		t.Fatal("kernal")
	}
	kernalSource = func() (string, error) { return "NOP", nil }
	monitorSource = func() (string, error) { return "", io.EOF }
	if _, err := New(); err == nil {
		t.Fatal("monitor")
	}
	monitorSource = origM
	assembleMem = func(*cpu.CPU, string) (uint16, error) { return 0, io.EOF }
	if _, err := New(); err == nil {
		t.Fatal("assemble")
	}
	assembleMem = func(c *cpu.CPU, source string) (uint16, error) {
		if source == "NOP" {
			return 0, io.EOF
		}
		return origA(c, source)
	}
	kernalSource = origK
	monitorSource = func() (string, error) { return "NOP", nil }
	if _, err := New(); err == nil {
		t.Fatal("assemble monitor")
	}
}
