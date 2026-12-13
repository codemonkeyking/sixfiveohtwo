package monitor

import (
	"bufio"
	"bytes"
	"errors"
	"fmt"
	"io"
	"io/fs"
	"os"

	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
	"github.com/codemonkeyking/sixfiveohtwo/internal/display"
)

// Editor host requests (ADR 0059). The resident editor at $E400 stores one
// of these at $28 and calls YIELD.
const (
	ReqOpen        = 7
	ReqWrite       = 8
	ReqScreenOn    = 9
	ReqScreenOff   = 10
	EditorBufBase  = 0x2000
	EditorBufEnd   = 0xa000
	EditorBufBytes = EditorBufEnd - EditorBufBase

	editStatus = 0x29
	editLenLo  = 0x2a
	editLenHi  = 0x2b
	editMsgMax = 200

	editOK    = 0
	editNew   = 1
	editError = 2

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

// Screen shows the 80x24 text page while the editor is open.
type Screen interface {
	Enter()
	Paint(c *cpu.CPU)
	Leave()
}

// ANSIScreen paints the text page on a terminal with ANSI escapes.
type ANSIScreen struct {
	Out io.Writer
}

func (s ANSIScreen) Enter() {
	_, _ = io.WriteString(s.Out, "\x1b[2J\x1b[H")
}

func (s ANSIScreen) Paint(c *cpu.CPU) {
	_, _ = io.WriteString(s.Out, "\x1b[H"+display.FormatTextPage(c))
}

func (s ANSIScreen) Leave() {
	_, _ = io.WriteString(s.Out, "\x1b[0m\x1b[2J\x1b[H")
}

func setEditMessage(c *cpu.CPU, message string) {
	if len(message) > editMsgMax {
		message = message[:editMsgMax]
	}
	for i := 0; i < len(message); i++ {
		c.Memory[0x0200+i] = message[i]
	}
	c.Memory[0x0200+len(message)] = 0
}

func setEditLength(c *cpu.CPU, n int) {
	c.Memory[editLenLo] = byte(n)
	c.Memory[editLenHi] = byte(n >> 8)
}

// EditorText turns file bytes into the editor's buffer form: CR before LF
// dropped and one trailing LF removed.
func EditorText(raw []byte) []byte {
	text := bytes.ReplaceAll(raw, []byte("\r\n"), []byte("\n"))
	return bytes.TrimSuffix(text, []byte("\n"))
}

// serviceOpen reads path into the top of the aux gap buffer through the
// RAMWRT window the editor has switched on.
func serviceOpen(c *cpu.CPU, path string) {
	raw, err := os.ReadFile(path)
	if errors.Is(err, fs.ErrNotExist) {
		setEditLength(c, 0)
		c.Memory[editStatus] = editNew
		return
	}
	if err != nil {
		setEditMessage(c, err.Error())
		c.Memory[editStatus] = editError
		return
	}
	text := EditorText(raw)
	if len(text) > EditorBufBytes {
		setEditMessage(c, fmt.Sprintf("file too large: %d bytes (limit %d): %s", len(raw), EditorBufBytes, path))
		c.Memory[editStatus] = editError
		return
	}
	start := EditorBufEnd - len(text)
	for i, b := range text {
		cpu.Store(c, uint16(start+i), b)
	}
	setEditLength(c, len(text))
	c.Memory[editStatus] = editOK
}

// serviceWrite saves the compacted buffer at $2000 to path, ending in LF.
func serviceWrite(c *cpu.CPU, path string) {
	n := int(c.Memory[editLenLo]) | int(c.Memory[editLenHi])<<8
	out := make([]byte, 0, n+1)
	for i := 0; i < n; i++ {
		out = append(out, cpu.Load(c, uint16(EditorBufBase+i)))
	}
	if n > 0 {
		out = append(out, '\n')
	}
	if err := os.WriteFile(path, out, 0o644); err != nil {
		setEditMessage(c, err.Error())
		c.Memory[editStatus] = editError
		return
	}
	c.Memory[editStatus] = editOK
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
