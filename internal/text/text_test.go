package text_test

import (
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/text"
)

func TestPackColorErrors(t *testing.T) {
	if _, err := text.PackColor(16, 0); err == nil {
		t.Fatal("fg")
	}
	if err := text.WriteString(new(text.Bank), 99, 0, "x", 1, 0); err == nil {
		t.Fatal("row")
	}
}

func TestWriteStringPastTheLastCellNamesTheText(t *testing.T) {
	b := new(text.Bank)
	err := text.WriteString(b, text.TextRows-1, text.TextColumns-1, "ab", 1, 0)
	if err == nil || err.Error() != "text of 2 bytes does not fit from row 23, column 79" {
		t.Fatalf("err %v", err)
	}
	if b[text.TextBase+text.TextCells-1] != 0 {
		t.Fatal("a partial write was made")
	}
	if err := text.WriteString(b, text.TextRows-1, text.TextColumns-1, "a", 1, 0); err != nil {
		t.Fatal(err)
	}
}
