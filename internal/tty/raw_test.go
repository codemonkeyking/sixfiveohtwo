package tty_test

import (
	"os"
	"strings"
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/tty"
)

func TestRawNonFileIsNoop(t *testing.T) {
	restore := tty.Raw(strings.NewReader("5"))
	restore()
}

func TestRawPipeIsNoop(t *testing.T) {
	reader, writer, err := os.Pipe()
	if err != nil {
		t.Fatal(err)
	}
	defer func() { _ = reader.Close() }()
	defer func() { _ = writer.Close() }()
	restore := tty.Raw(reader)
	restore()
}
