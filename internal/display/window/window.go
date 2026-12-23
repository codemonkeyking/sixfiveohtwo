package window

import (
	"fmt"
	"image"
	"image/color"
	"os"
	"os/signal"
	"runtime"
	"sync"
	"sync/atomic"
	"syscall"

	"fyne.io/fyne/v2"
	"fyne.io/fyne/v2/app"
	"fyne.io/fyne/v2/canvas"
	"fyne.io/fyne/v2/driver/desktop"
	"fyne.io/fyne/v2/theme"
	"fyne.io/fyne/v2/widget"

	"github.com/codemonkeyking/sixfiveohtwo/internal/display"
	"github.com/codemonkeyking/sixfiveohtwo/internal/keyboard"
	"github.com/codemonkeyking/sixfiveohtwo/internal/text"
)

var (
	_ display.Sink       = (*Screen)(nil)
	_ display.BitmapSink = (*Screen)(nil)
	_ keyboard.Source    = (*Screen)(nil)
	_ keyboard.Tryer     = (*Screen)(nil)
)

type Screen struct {
	app        fyne.App
	win        fyne.Window
	grid       *widget.TextGrid
	raster     *canvas.Image
	ready      chan struct{}
	once       sync.Once
	done       chan struct{}
	keys       chan byte
	keysOnce   sync.Once
	keysMu     sync.Mutex
	keysClosed bool
	sig        chan os.Signal
	interrupt  atomic.Pointer[func() bool]
}

// SetInterrupt makes Ctrl+C call f first; when f reports true the window
// stays open (a shell program was stopped instead).
func (s *Screen) SetInterrupt(f func() bool) {
	s.interrupt.Store(&f)
}

func (s *Screen) interrupted() bool {
	f := s.interrupt.Load()
	return f != nil && (*f)()
}

func Open() (*Screen, error) {
	if err := available(); err != nil {
		return nil, err
	}
	a := app.NewWithID("github.com.codemonkeyking.sixfiveohtwo")
	w := a.NewWindow(Title(""))
	grid := widget.NewTextGrid()
	grid.Scroll = fyne.ScrollNone
	applyPage(grid, blankCells())
	raster := canvas.NewImageFromImage(image.NewRGBA(image.Rect(0, 0, 320, 200)))
	raster.FillMode = canvas.ImageFillStretch
	raster.SetMinSize(fyne.NewSize(640, 400))
	w.SetContent(grid)
	w.Resize(pageSize())
	w.SetFixedSize(false)
	s := &Screen{
		app:    a,
		win:    w,
		grid:   grid,
		raster: raster,
		ready:  make(chan struct{}),
		done:   make(chan struct{}),
		keys:   make(chan byte, 16),
		sig:    make(chan os.Signal, 1),
	}
	go func() {
		<-s.sig
		s.closeKeys()
		os.Exit(0)
	}()
	a.Lifecycle().SetOnStarted(func() {
		w.Resize(pageSize())
		s.catchInterrupt()
		close(s.ready)
	})
	w.SetOnClosed(func() {
		s.closeKeys()
		s.once.Do(func() { close(s.done) })
	})
	w.Canvas().SetOnTypedRune(func(r rune) {
		if r >= 0x20 && r <= 0x7e {
			s.Enqueue(byte(r))
		}
	})
	w.Canvas().SetOnTypedKey(func(ev *fyne.KeyEvent) {
		if b, ok := KeyByte(ev.Name); ok {
			s.Enqueue(b)
		}
	})
	if d, ok := w.Canvas().(desktop.Canvas); ok {
		d.SetOnKeyDown(s.tabDown)
	}
	for name, b := range CtrlKeys {
		w.Canvas().AddShortcut(&desktop.CustomShortcut{KeyName: name, Modifier: fyne.KeyModifierControl}, func(fyne.Shortcut) {
			s.Enqueue(b)
		})
	}
	w.Canvas().AddShortcut(&desktop.CustomShortcut{KeyName: fyne.KeyC, Modifier: fyne.KeyModifierControl}, func(fyne.Shortcut) {
		if s.interrupted() {
			return
		}
		s.closeKeys()
		s.app.Quit()
	})
	s.catchInterrupt()
	return s, nil
}

// tabDown queues Tab on key down: with nothing focused, Fyne takes Tab for
// focus traversal and never reports it as a typed key.
func (s *Screen) tabDown(ev *fyne.KeyEvent) {
	if ev.Name == fyne.KeyTab {
		b, _ := KeyByte(ev.Name)
		s.Enqueue(b)
	}
}

func (s *Screen) Paint(page [][]display.Cell) {
	<-s.ready
	fyne.DoAndWait(func() {
		applyPage(s.grid, page)
		s.show(s.grid, pageSize())
	})
}

// Title is the window title for a loaded program name; an empty name gives
// the plain title.
func Title(name string) string {
	if name == "" {
		return "sixfiveohtwo"
	}
	return "sixfiveohtwo - " + name
}

// SetTitle names the loaded program in the window title.
func (s *Screen) SetTitle(name string) {
	<-s.ready
	fyne.DoAndWait(func() {
		s.win.SetTitle(Title(name))
	})
}

func (s *Screen) PaintBitmap(img *image.RGBA) {
	<-s.ready
	fyne.DoAndWait(func() {
		s.raster.Image = img
		s.raster.Refresh()
		s.show(s.raster, fyne.NewSize(640, 400))
	})
}

// show puts content in the window when the screen mode changes. Doing it for
// every frame lays the window out and draws it again, too slow for 60 a second.
func (s *Screen) show(content fyne.CanvasObject, size fyne.Size) {
	if s.win.Content() == content {
		return
	}
	s.win.SetContent(content)
	s.win.Resize(size)
}

func (s *Screen) Enqueue(b byte) {
	s.keysMu.Lock()
	defer s.keysMu.Unlock()
	if s.keysClosed {
		return
	}
	select {
	case s.keys <- b:
	default:
	}
}

func (s *Screen) Read() (byte, bool) {
	b, ok := <-s.keys
	return b, ok
}

func (s *Screen) TryRead() (byte, bool, bool) {
	select {
	case b, ok := <-s.keys:
		if !ok {
			return 0, false, true
		}
		return b, true, false
	default:
		return 0, false, false
	}
}

func (s *Screen) closeKeys() {
	s.keysOnce.Do(func() {
		s.keysMu.Lock()
		s.keysClosed = true
		close(s.keys)
		s.keysMu.Unlock()
	})
}

func (s *Screen) Run() {
	s.win.ShowAndRun()
}

func (s *Screen) Close() {
	s.closeKeys()
	s.once.Do(func() { close(s.done) })
	fyne.Do(func() {
		s.app.Quit()
	})
}

// GLFW can steal SIGINT; take it back so terminal Ctrl+C exits.
func (s *Screen) catchInterrupt() {
	signal.Reset(os.Interrupt, syscall.SIGTERM)
	signal.Notify(s.sig, os.Interrupt, syscall.SIGTERM)
}

func (s *Screen) Done() <-chan struct{} {
	return s.done
}

func (s *Screen) Ready() <-chan struct{} {
	return s.ready
}

func available() error {
	if os.Getenv("GO65_NO_WINDOW") != "" {
		return fmt.Errorf("window disabled")
	}
	if runtime.GOOS == "linux" && os.Getenv("DISPLAY") == "" && os.Getenv("WAYLAND_DISPLAY") == "" {
		return fmt.Errorf("no display")
	}
	return nil
}

func pageSize() fyne.Size {
	th := fyne.CurrentApp().Settings().Theme()
	size := fyne.MeasureText("M", th.Size(theme.SizeNameText), fyne.TextStyle{Monospace: true})
	return fyne.NewSize(size.Width*float32(text.TextColumns), size.Height*float32(text.TextRows))
}

func applyPage(grid *widget.TextGrid, page [][]display.Cell) {
	rows := make([]widget.TextGridRow, text.TextRows)
	for r := 0; r < text.TextRows; r++ {
		cells := make([]widget.TextGridCell, text.TextColumns)
		for c := 0; c < text.TextColumns; c++ {
			ch := byte(' ')
			fg, bg := [4]byte{0, 0, 0, 255}, [4]byte{0, 0, 0, 255}
			if r < len(page) && c < len(page[r]) {
				ch = page[r][c].Ch
				fg = page[r][c].FG
				bg = page[r][c].BG
				if fg[3] == 0 {
					fg[3] = 255
				}
				if bg[3] == 0 {
					bg[3] = 255
				}
			}
			cells[c] = widget.TextGridCell{
				Rune: rune(ch),
				Style: &widget.CustomTextGridStyle{
					TextStyle: fyne.TextStyle{Monospace: true},
					FGColor:   nrgba(fg),
					BGColor:   nrgba(bg),
				},
			}
		}
		rows[r] = widget.TextGridRow{Cells: cells}
	}
	grid.Rows = rows
	grid.Refresh()
}

func nrgba(c [4]byte) color.NRGBA {
	return color.NRGBA{R: c[0], G: c[1], B: c[2], A: c[3]}
}

func blankCells() [][]display.Cell {
	page := make([][]display.Cell, text.TextRows)
	for r := range page {
		page[r] = make([]display.Cell, text.TextColumns)
		for c := range page[r] {
			page[r][c] = display.Cell{Ch: ' '}
		}
	}
	return page
}

// CtrlKeys are the Ctrl+letter chords the window sends as control bytes:
// Ctrl+F $06 (page forward) and Ctrl+B $02 (page back), ADR 0060, and
// Ctrl+D $04 (end of input for the shell's cat >), ADR 0065.
var CtrlKeys = map[fyne.KeyName]byte{fyne.KeyF: 0x06, fyne.KeyB: 0x02, fyne.KeyD: 0x04}

// KeyByte maps a non-printing window key to the byte RDKEY sees: Enter
// $0D, Escape $1B, Backspace and Delete $7F, the arrows Left $08, Right $15, Up $10,
// Down $0E (ADR 0059), PageDown $06, PageUp $02, Insert $0F (ADR 0060), and Tab $09.
func KeyByte(name fyne.KeyName) (byte, bool) {
	switch name {
	case fyne.KeyReturn, fyne.KeyEnter:
		return 0x0d, true
	case fyne.KeyEscape:
		return 0x1b, true
	case fyne.KeyBackspace, fyne.KeyDelete:
		return 0x7f, true
	case fyne.KeyLeft:
		return 0x08, true
	case fyne.KeyRight:
		return 0x15, true
	case fyne.KeyUp:
		return 0x10, true
	case fyne.KeyDown:
		return 0x0e, true
	case fyne.KeyPageDown:
		return 0x06, true
	case fyne.KeyPageUp:
		return 0x02, true
	case fyne.KeyInsert:
		return 0x0f, true
	case fyne.KeyTab:
		return 0x09, true
	}
	return 0, false
}
