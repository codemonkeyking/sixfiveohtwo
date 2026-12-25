// Command hosttrace is the Go side of `make parity` for the assembler and the
// screen (ADR 0135). crates/load/examples/hosttrace.rs does the same in Rust;
// see cputrace for the rules.
//
//	hosttrace [-block name] -cases sources.txt file.asm ...
package main

import (
	"flag"
	"fmt"
	"image"
	"os"
	"path/filepath"
	"strings"
	"unicode/utf8"

	"github.com/codemonkeyking/sixfiveohtwo/internal/assemble"
	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
	"github.com/codemonkeyking/sixfiveohtwo/internal/display"
	"github.com/codemonkeyking/sixfiveohtwo/internal/parity/trace"
	"github.com/codemonkeyking/sixfiveohtwo/internal/text"
)

const (
	damagedLines  = 40000 // to assemble for each file
	damagedCopies = 200   // at most
	screenBlocks  = 12
	screenCases   = 5
)

func memory(b *[65536]byte) string {
	return fmt.Sprintf("%016X", trace.Digest(trace.Basis, b[:]))
}

// message is an error text. One that quotes a damaged character may differ.
func message(err error) string {
	if !utf8.ValidString(err.Error()) {
		return "invalid UTF-8"
	}
	return err.Error()
}

func outcome(c *cpu.CPU, origin uint16, segments []assemble.Segment, err error) string {
	result := fmt.Sprintf("origin %04X", origin)
	if err != nil {
		result = "error " + message(err)
	}
	for _, s := range segments {
		result += fmt.Sprintf(" segment %d of %d: %016X", s.N, len(s.Bytes), trace.Digest(trace.Basis, s.Bytes))
	}
	return result + " " + cpu.FormatState(c) + " memory " + memory(&c.Memory)
}

func file(path string, line func(string)) {
	c := cpu.New()
	origin, err := assemble.AssembleFile(c, path)
	line(outcome(c, origin, nil, err))
	body, err := os.ReadFile(path)
	if err != nil {
		line(message(err))
		return
	}
	overlays(string(body), filepath.Dir(path), line)
}

func overlays(source, dir string, line func(string)) {
	c := cpu.New()
	origin, segments, err := assemble.AssembleOverlays(c, source, dir, dir, nil)
	line(outcome(c, origin, segments, err))
}

const damage = " \t\r\v,;:\"'()#$<>+=*.AXYaxy019\xa0\xc2"

// spoil makes one small change somewhere in body.
func spoil(body []byte, r *trace.Random) []byte {
	kind, at := r.Below(6), int(r.Below(uint64(len(body))))
	head, tail := string(body[:at]), string(body[at+1:])
	was := string(body[at : at+1])
	start := strings.LastIndexByte(head, '\n') + 1
	end := at + strings.IndexByte(string(body[at:])+"\n", '\n')
	switch kind {
	case 0:
		return []byte(head + tail)
	case 1:
		return []byte(head + was + was + tail)
	case 2:
		if tail == "" {
			return body
		}
		return []byte(head + tail[:1] + was + tail[1:])
	case 3:
		c := damage[r.Below(uint64(len(damage)))]
		return []byte(head + string([]byte{c}) + tail)
	case 4:
		return []byte(string(body[:start]) + string(body[end:]))
	default:
		return []byte(string(body[:end]) + "\n" + string(body[start:end]) + string(body[end:]))
	}
}

func damaged(path string, r *trace.Random, line func(string)) {
	body, err := os.ReadFile(path)
	if err != nil || len(body) == 0 {
		line("no source")
		return
	}
	copies := min(damagedCopies, damagedLines/(strings.Count(string(body), "\n")+1)+1)
	for range copies {
		source := body
		n := r.Below(3) + 1
		for range n {
			source = spoil(source, r)
			if len(source) == 0 {
				source = body
			}
		}
		overlays(string(source), filepath.Dir(path), line)
	}
}

func textCells(r *trace.Random, line func(string)) {
	result := func(v int, err error) string {
		if err != nil {
			return err.Error()
		}
		return fmt.Sprintf("%04X", v)
	}
	for row := -1; row <= 24; row++ {
		for col := -1; col <= 80; col++ {
			g, err := text.GlyphAddress(row, col)
			c, err2 := text.ColorAddress(row, col)
			line(result(g, err) + " " + result(c, err2))
		}
	}
	for fg := -1; fg <= 16; fg++ {
		for bg := -1; bg <= 16; bg++ {
			c, err := text.PackColor(fg, bg)
			line(result(int(c), err))
		}
	}
	b := new(text.Bank)
	text.InitPalette(b)
	text.InitFont(b)
	line(memory(b))
	for slot := -1; slot <= 256; slot++ {
		c, err := text.ReadPalette(b, slot)
		line(fmt.Sprintf("%d %d %d %d ", c[0], c[1], c[2], c[3]) + fmt.Sprint(err == nil))
	}
	for c := range 256 {
		line(fmt.Sprintf("%X", text.Glyph(byte(c))))
	}
	for range 200 {
		row, col := int(r.Below(26))-1, int(r.Below(82))-1
		fg, bg := int(r.Below(18))-1, int(r.Below(18))-1
		n := int(r.Below(200))
		err := text.WriteString(b, row, col, strings.Repeat("x", n), fg, bg)
		line(result(0, err) + " " + memory(b))
	}
}

func screens(r *trace.Random, line func(string)) {
	fill := func() *[65536]byte {
		b := new([65536]byte)
		for i := 0; i < len(b); i += 8 {
			v := r.Next()
			for j := range 8 {
				b[i+j] = byte(v >> (8 * j))
			}
		}
		return b
	}
	digest := func(s string) string {
		return fmt.Sprintf("%d %016X", len(s), trace.Digest(trace.Basis, []byte(s)))
	}
	picture := func(img *image.RGBA) string {
		size := img.Bounds().Size()
		return fmt.Sprintf("%dx%d %s", size.X, size.Y, digest(string(img.Pix)))
	}
	for i := range screenCases {
		b, shown, other := fill(), fill(), fill()
		if i%2 == 0 { // mostly text, and mostly opaque
			for at := text.TextBase; at < text.TextBase+text.TextCells; at++ {
				b[at] &= 0x7f
			}
			for slot := range text.PaletteSlots {
				if slot%4 != 0 {
					b[text.PaletteBase+slot*4+3] = 255
				}
			}
		}
		line("glyphs " + digest(display.FormatGlyphPage(b)))
		line("plain " + digest(display.FormatPlainPage(b)))
		line("color " + digest(display.FormatTextPage(b)))
		line("text " + picture(display.Snapshot(0, b, shown, other)))
		line("blended " + picture(display.Snapshot(1, b, shown, other)))
		line("alone " + picture(display.Snapshot(1, b, shown, nil)))
		line("none " + picture(display.Snapshot(1, b, nil, other)))
	}
}

func main() {
	only := flag.String("block", "", "print the cases of this block in full")
	cases := flag.String("cases", "", "sources with a line of %% after each")
	flag.Parse()
	sources, err := os.ReadFile(*cases)
	if err != nil {
		fmt.Fprintln(os.Stderr, "hosttrace:", err)
		os.Exit(1)
	}
	trace.Run(*only, func(t *trace.Trace) {
		for i, source := range strings.Split(string(sources), "%%\n") {
			t.Block(fmt.Sprintf("source %d", i), func(_ *trace.Random, line func(string)) {
				overlays(source, ".", line)
				c := cpu.New()
				origin, err := assemble.Assemble(c, source)
				line(outcome(c, origin, nil, err))
			})
		}
		for _, path := range flag.Args() {
			t.Block("file "+path, func(_ *trace.Random, line func(string)) { file(path, line) })
			t.Block("damaged "+path, func(r *trace.Random, line func(string)) { damaged(path, r, line) })
		}
		t.Block("text", textCells)
		for i := range screenBlocks {
			t.Block(fmt.Sprintf("screen %d", i), screens)
		}
	})
}
