package text_test

import (
	"testing"

	"github.com/codemonkeyking/sixtyfiveohtwo/internal/cpu"
	"github.com/codemonkeyking/sixtyfiveohtwo/internal/text"
)

func TestPackColorErrors(t *testing.T) {
	if _, err := text.PackColor(16, 0); err == nil {
		t.Fatal("fg")
	}
	if err := text.WriteString(cpu.New(), 99, 0, "x", 1, 0); err == nil {
		t.Fatal("row")
	}
}
