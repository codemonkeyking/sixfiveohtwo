package monitor

import (
	"bufio"
	"bytes"
	"io"
	"testing"
)

func readAll(t *testing.T, r *bufio.Reader) []byte {
	t.Helper()
	var keys []byte
	for {
		k, err := readKey(r)
		if err == io.EOF {
			return keys
		}
		if err != nil {
			t.Fatal(err)
		}
		keys = append(keys, k)
	}
}

func TestReadKeyFoldsTildeSequences(t *testing.T) {
	r := bufio.NewReader(bytes.NewReader([]byte("\x1b[6~\x1b[5~\x1b[2~\x1b[A\x06")))
	got := readAll(t, r)
	want := []byte{KeyPageDown, KeyPageUp, KeyInsert, KeyUp, KeyPageDown}
	if !bytes.Equal(got, want) {
		t.Fatalf("% X", got)
	}
}

// A lone ESC whose [5~ arrives in a later read is not folded.
func TestReadKeyLoneEscapeThenTilde(t *testing.T) {
	pr, pw := io.Pipe()
	r := bufio.NewReader(pr)
	go func() {
		_, _ = pw.Write([]byte{KeyEscape})
		_, _ = pw.Write([]byte("[5~"))
		_ = pw.Close()
	}()
	got := readAll(t, r)
	want := []byte{KeyEscape, '[', '5', '~'}
	if !bytes.Equal(got, want) {
		t.Fatalf("% X", got)
	}
}
