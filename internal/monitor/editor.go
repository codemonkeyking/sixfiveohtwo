package monitor

import (
	"bufio"
	"io"

	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
	"github.com/codemonkeyking/sixfiveohtwo/internal/display"
)

// Full-screen requests (ADR 0059, now the OS SCREEN syscall, ADR 0065),
// and the aux gap buffer /bin/vi keeps behind the $2000-$9FFF window.
const (
	ReqScreenOn    = 9
	ReqScreenOff   = 10
	EditorBufBase  = 0x2000
	EditorBufEnd   = 0xa000
	EditorBufBytes = EditorBufEnd - EditorBufBase

	KeyLeft      = 0x08
	KeyRight     = 0x15
	KeyUp        = 0x10
	KeyDown      = 0x0e
	KeyEscape    = 0x1b
	KeyBackspace = 0x7f
	KeyPageDown  = 0x06
	KeyPageUp    = 0x02
	KeyInsert    = 0x0f
)

// Screen shows the 80x24 text page while a full-screen program (vi) runs.
type Screen interface {
	Enter()
	Paint(c *cpu.CPU)
	Leave()
}

// ANSIScreen paints the text page on a terminal with ANSI escapes.
type ANSIScreen struct {
	Out  io.Writer
	Text *[65536]byte
}

func (s ANSIScreen) Enter() {
	_, _ = io.WriteString(s.Out, "\x1b[2J\x1b[H")
}

func (s ANSIScreen) Paint(*cpu.CPU) {
	if s.Text == nil {
		return
	}
	_, _ = io.WriteString(s.Out, "\x1b[H"+display.FormatTextPage(s.Text))
}

func (s ANSIScreen) Leave() {
	_, _ = io.WriteString(s.Out, "\x1b[0m\x1b[2J\x1b[H")
}

func arrowKey(final byte) (byte, bool) {
	switch final {
	case 'A':
		return KeyUp, true
	case 'B':
		return KeyDown, true
	case 'C':
		return KeyRight, true
	case 'D':
		return KeyLeft, true
	}
	return 0, false
}

// tildeKey maps the digit of ESC [ n ~ to Insert (2), Delete (3, sent
// as Backspace), PageUp (5), or PageDown (6).
func tildeKey(digit byte) (byte, bool) {
	switch digit {
	case '2':
		return KeyInsert, true
	case '3':
		return KeyBackspace, true
	case '5':
		return KeyPageUp, true
	case '6':
		return KeyPageDown, true
	}
	return 0, false
}

// TranslateKeys turns terminal bytes into key bytes: ESC [ A-D (or ESC O
// A-D) become one arrow key, ESC [ 2|3|5|6 ~ become Insert, Backspace,
// PageUp, or PageDown, Backspace $08 becomes $7F, and LF becomes CR.
func TranslateKeys(raw []byte) []byte {
	var keys []byte
	for i := 0; i < len(raw); i++ {
		b := raw[i]
		if b == KeyEscape && i+3 < len(raw) && raw[i+1] == '[' && raw[i+3] == '~' {
			if k, ok := tildeKey(raw[i+2]); ok {
				keys = append(keys, k)
				i += 3
				continue
			}
		}
		if b == KeyEscape && i+2 < len(raw) && (raw[i+1] == '[' || raw[i+1] == 'O') {
			if k, ok := arrowKey(raw[i+2]); ok {
				keys = append(keys, k)
				i += 2
				continue
			}
		}
		keys = append(keys, translateKey(b))
	}
	return keys
}

func translateKey(b byte) byte {
	code := normalizeKey(b)
	if code == 0x08 {
		return KeyBackspace
	}
	return code
}

// readKey reads one key from a terminal, folding an arrow or ESC [ n ~
// sequence that arrived in the same read into one key. A lone ESC stays $1B.
func readKey(reader *bufio.Reader) (byte, error) {
	b, err := reader.ReadByte()
	if err != nil {
		return 0, err
	}
	if b == KeyEscape && reader.Buffered() >= 3 {
		next, _ := reader.Peek(3)
		if next[0] == '[' && next[2] == '~' {
			if k, ok := tildeKey(next[1]); ok {
				_, _ = reader.Discard(3)
				return k, nil
			}
		}
	}
	if b == KeyEscape && reader.Buffered() >= 2 {
		next, _ := reader.Peek(2)
		if next[0] == '[' || next[0] == 'O' {
			if k, ok := arrowKey(next[1]); ok {
				_, _ = reader.Discard(2)
				return k, nil
			}
		}
	}
	return translateKey(b), nil
}
