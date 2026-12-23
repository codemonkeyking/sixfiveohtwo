package window

import (
	"image"
	"image/color"
	"testing"

	"fyne.io/fyne/v2"
	"fyne.io/fyne/v2/canvas"
	"fyne.io/fyne/v2/test"
	"fyne.io/fyne/v2/widget"

	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
	"github.com/codemonkeyking/sixfiveohtwo/internal/display"
	"github.com/codemonkeyking/sixfiveohtwo/internal/keyboard"
	"github.com/codemonkeyking/sixfiveohtwo/internal/text"
)

func TestApplyPageUsesPalette(t *testing.T) {
	a := test.NewApp()
	t.Cleanup(a.Quit)
	c := new(text.Bank)
	text.InitPalette(c)
	c[0x0400] = 'A'
	c[0x0b80] = 0x17
	grid := widget.NewTextGrid()
	applyPage(grid, display.FormatCells(c))
	if len(grid.Rows) < 1 || len(grid.Rows[0].Cells) < 1 {
		t.Fatalf("rows %d", len(grid.Rows))
	}
	cell := grid.Rows[0].Cells[0]
	if cell.Rune != 'A' {
		t.Fatalf("home %q", cell.Rune)
	}
	fg, _ := text.ReadPalette(c, 1)
	bg, _ := text.ReadPalette(c, 7)
	if !sameRGB(cell.Style.TextColor(), nrgba(fg)) {
		t.Fatalf("fg %#v", cell.Style.TextColor())
	}
	if !sameRGB(cell.Style.BackgroundColor(), nrgba(bg)) {
		t.Fatalf("bg %#v", cell.Style.BackgroundColor())
	}
}

func TestWindowKeysFillLatch(t *testing.T) {
	s := &Screen{keys: make(chan byte, 16), done: make(chan struct{})}
	c := cpu.New()
	dev := keyboard.NewDevice(c, nil)
	dev.SetSource(s)
	s.Enqueue(0x31)
	if !dev.Fill() || c.Memory[0x27] != 0xb1 {
		t.Fatalf("$27=%02X fill", c.Memory[0x27])
	}
	c.Memory[0x27] = 0
	s.Enqueue(0x0d)
	if !dev.Fill() || c.Memory[0x27] != 0x8d {
		t.Fatalf("enter $27=%02X", c.Memory[0x27])
	}
	c.Memory[0x27] = 0
	s.closeKeys()
	if dev.Fill() || c.Memory[0x27] != 0 {
		t.Fatalf("closed $27=%02X", c.Memory[0x27])
	}
}

func TestEnqueueAfterCloseKeysDoesNotPanic(t *testing.T) {
	s := &Screen{keys: make(chan byte, 1), done: make(chan struct{})}
	s.closeKeys()
	s.Enqueue(0x60)
	if _, ready, halt := s.TryRead(); ready || !halt {
		t.Fatalf("ready=%v halt=%v", ready, halt)
	}
}

func TestTryReadDoesNotBlock(t *testing.T) {
	s := &Screen{keys: make(chan byte, 1), done: make(chan struct{})}
	if _, ready, halt := s.TryRead(); ready || halt {
		t.Fatal("empty")
	}
	s.Enqueue(0x31)
	b, ready, halt := s.TryRead()
	if !ready || halt || b != 0x31 {
		t.Fatalf("b=%02X ready=%v halt=%v", b, ready, halt)
	}
}

func sameRGB(got, want color.Color) bool {
	if got == nil {
		return false
	}
	gr, gg, gb, _ := got.RGBA()
	wr, wg, wb, _ := want.RGBA()
	return gr == wr && gg == wg && gb == wb
}

func TestKeyByteMapsEditingKeys(t *testing.T) {
	cases := map[fyne.KeyName]byte{
		fyne.KeyReturn: 0x0d, fyne.KeyEnter: 0x0d, fyne.KeyEscape: 0x1b, fyne.KeyBackspace: 0x7f, fyne.KeyDelete: 0x7f,
		fyne.KeyLeft: 0x08, fyne.KeyRight: 0x15, fyne.KeyUp: 0x10, fyne.KeyDown: 0x0e,
		fyne.KeyPageDown: 0x06, fyne.KeyPageUp: 0x02, fyne.KeyInsert: 0x0f, fyne.KeyTab: 0x09,
	}
	for name, want := range cases {
		if got, ok := KeyByte(name); !ok || got != want {
			t.Fatalf("%s = %02X %v", name, got, ok)
		}
	}
	if _, ok := KeyByte(fyne.KeyF1); ok {
		t.Fatal("F1 mapped")
	}
}

func TestTabDownQueuesOnlyTab(t *testing.T) {
	s := &Screen{keys: make(chan byte, 2)}
	s.tabDown(&fyne.KeyEvent{Name: fyne.KeyReturn})
	s.tabDown(&fyne.KeyEvent{Name: fyne.KeyTab})
	if len(s.keys) != 1 {
		t.Fatalf("queued %d keys", len(s.keys))
	}
	if got := <-s.keys; got != 0x09 {
		t.Fatalf("Tab = %02X", got)
	}
}

func TestCtrlKeysPage(t *testing.T) {
	if CtrlKeys[fyne.KeyF] != 0x06 || CtrlKeys[fyne.KeyB] != 0x02 || CtrlKeys[fyne.KeyD] != 0x04 || len(CtrlKeys) != 3 {
		t.Fatalf("%v", CtrlKeys)
	}
}

func TestSetInterrupt(t *testing.T) {
	s := &Screen{keys: make(chan byte, 1), done: make(chan struct{})}
	if s.interrupted() {
		t.Fatal("interrupted with no hook")
	}
	stop := false
	s.SetInterrupt(func() bool { return stop })
	if s.interrupted() {
		t.Fatal("hook returned false")
	}
	stop = true
	if !s.interrupted() {
		t.Fatal("hook returned true")
	}
}

func TestTitleNamesProgram(t *testing.T) {
	if Title("") != "sixfiveohtwo" || Title("hello") != "sixfiveohtwo - hello" {
		t.Fatalf("%q %q", Title(""), Title("hello"))
	}
	a := test.NewApp()
	defer a.Quit()
	s := &Screen{app: a, win: a.NewWindow(Title("")), ready: make(chan struct{})}
	close(s.ready)
	s.SetTitle("hello")
	if got := s.win.Title(); got != "sixfiveohtwo - hello" {
		t.Fatalf("title %q", got)
	}
}

// countingWindow counts the calls that lay the window out again.
type countingWindow struct {
	fyne.Window
	contents, resizes int
}

func (w *countingWindow) SetContent(o fyne.CanvasObject) {
	w.contents++
	w.Window.SetContent(o)
}

func (w *countingWindow) Resize(size fyne.Size) {
	w.resizes++
	w.Window.Resize(size)
}

func TestPaintLaysOutOnlyWhenTheModeChanges(t *testing.T) {
	a := test.NewApp()
	defer a.Quit()
	w := &countingWindow{Window: a.NewWindow("")}
	s := &Screen{app: a, win: w, grid: widget.NewTextGrid(), raster: canvas.NewImageFromImage(nil), ready: make(chan struct{})}
	close(s.ready)
	first, second := image.NewRGBA(image.Rect(0, 0, 320, 200)), image.NewRGBA(image.Rect(0, 0, 320, 200))
	s.PaintBitmap(first)
	s.PaintBitmap(second)
	if w.contents != 1 || w.resizes != 1 {
		t.Fatalf("bitmap: %d contents, %d resizes", w.contents, w.resizes)
	}
	if w.Content() != s.raster || s.raster.Image != second {
		t.Fatal("the second bitmap is not shown")
	}
	s.Paint(blankCells())
	s.Paint(blankCells())
	if w.contents != 2 || w.resizes != 2 || w.Content() != s.grid {
		t.Fatalf("text: %d contents, %d resizes", w.contents, w.resizes)
	}
}
