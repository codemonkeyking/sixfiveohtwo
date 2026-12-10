package tty_test

import (
	"os"
	"strings"
	"testing"

	"github.com/codemonkeyking/sixtyfiveohtwo/internal/tty"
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
	defer reader.Close()
	defer writer.Close()
	restore := tty.Raw(reader)
	restore()
}
