package window

import (
	"fmt"
	"image/color"
	"os"
	"runtime"
	"strings"
	"sync"

	"fyne.io/fyne/v2"
	"fyne.io/fyne/v2/app"
	"fyne.io/fyne/v2/widget"

	"github.com/codemonkeyking/sixfiveohtwo/internal/display"
	"github.com/codemonkeyking/sixfiveohtwo/internal/text"
)

var _ display.Sink = (*Screen)(nil)

var (
	Green = color.NRGBA{G: 0xff, A: 0xff}
	Black = color.NRGBA{A: 0xff}
)

type Screen struct {
	app   fyne.App
	win   fyne.Window
	grid  *widget.TextGrid
	ready chan struct{}
	once  sync.Once
	done  chan struct{}
}

func Open() (*Screen, error) {
	if err := available(); err != nil {
		return nil, err
	}
	a := app.NewWithID("github.com.codemonkeyking.sixfiveohtwo")
	w := a.NewWindow("sixfiveohtwo")
	grid := widget.NewTextGrid()
	applyPage(grid, blankPage())
	w.SetContent(grid)
	s := &Screen{app: a, win: w, grid: grid, ready: make(chan struct{}), done: make(chan struct{})}
	a.Lifecycle().SetOnStarted(func() { close(s.ready) })
	w.SetOnClosed(func() { s.once.Do(func() { close(s.done) }) })
	return s, nil
}

func (s *Screen) Paint(page string) {
	<-s.ready
	fyne.DoAndWait(func() {
		applyPage(s.grid, page)
	})
}

func (s *Screen) Run() {
	s.win.ShowAndRun()
}

func (s *Screen) Close() {
	fyne.Do(func() {
		s.win.Close()
	})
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

func applyPage(grid *widget.TextGrid, page string) {
	style := &widget.CustomTextGridStyle{FGColor: Green, BGColor: Black}
	lines := strings.Split(page, "\n")
	rows := make([]string, text.TextRows)
	for r := 0; r < text.TextRows; r++ {
		line := ""
		if r < len(lines) {
			line = lines[r]
		}
		if len(line) > text.TextColumns {
			line = line[:text.TextColumns]
		}
		if len(line) < text.TextColumns {
			line += strings.Repeat(" ", text.TextColumns-len(line))
		}
		rows[r] = line
	}
	grid.SetText(strings.Join(rows, "\n"))
	grid.SetStyleRange(0, 0, text.TextRows-1, text.TextColumns-1, style)
}

func blankPage() string {
	line := strings.Repeat(" ", text.TextColumns)
	rows := make([]string, text.TextRows)
	for i := range rows {
		rows[i] = line
	}
	return strings.Join(rows, "\n")
}
