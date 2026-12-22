package monitor

import (
	"io"
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/computer"
	"github.com/codemonkeyking/sixfiveohtwo/internal/osfs"
)

func ttyHost(t *testing.T, opts ...Option) (*Host, *osfs.FS) {
	t.Helper()
	fsys, err := osfs.Open(t.TempDir())
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() { _ = fsys.Close() })
	m, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	h := Attach(m.CPU, io.Discard, append([]Option{WithFS(fsys), WithPort(m)}, opts...)...)
	return h, fsys
}

func TestTtyKeyPollsWithoutWaiting(t *testing.T) {
	ready := []byte{'a'}
	_, fsys := ttyHost(t, WithTryKey(func() (byte, bool, bool) {
		if len(ready) == 0 {
			return 0, false, false
		}
		b := ready[0]
		ready = ready[1:]
		return b, true, false
	}))
	if fsys.Key == nil {
		t.Fatal("Key hook not wired")
	}
	if b, ok := fsys.Key(false); !ok || b != 'a' {
		t.Fatalf("got %q %v", b, ok)
	}
	if _, ok := fsys.Key(false); ok {
		t.Fatal("a key from an empty source")
	}
}

func TestTtyKeyWaitsAndTakesQueuedKeysFirst(t *testing.T) {
	h, fsys := ttyHost(t)
	h.keys = []byte{'q'}
	h.waitKey = func() (byte, bool) { return 'w', true }
	if b, _ := fsys.Key(true); b != 'q' {
		t.Fatalf("queued first, got %q", b)
	}
	if b, ok := fsys.Key(true); !ok || b != 'w' {
		t.Fatalf("wait, got %q %v", b, ok)
	}
	h.waitKey = func() (byte, bool) { return 0, false }
	if _, ok := fsys.Key(true); ok {
		t.Fatal("key after input ended")
	}
}

func TestTtyKeyEndsOnCtrlC(t *testing.T) {
	h, fsys := ttyHost(t)
	h.waitKey = func() (byte, bool) { return ctrlC, true }
	if _, ok := fsys.Key(true); ok {
		t.Fatal("Ctrl+C returned as a key")
	}
}
