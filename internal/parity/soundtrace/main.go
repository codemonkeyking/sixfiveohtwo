// Command soundtrace is the Go side of `make parity` for sound (ADR 0136).
// crates/sound/examples/soundtrace.rs does the same in Rust; see cputrace for
// the rules. Decoded MP3 samples round differently in the two, so they are
// written to files, and compared within a tolerance.
//
//	soundtrace [-block name] file.mp3 ...
//	soundtrace -pcm dir file.mp3 ...           write what the files decode to
//	soundtrace -compare dir,dir file.mp3 ...   compare what -pcm wrote
package main

import (
	"bytes"
	"encoding/binary"
	"flag"
	"fmt"
	"io"
	"os"
	"path/filepath"
	"strings"

	"github.com/codemonkeyking/sixfiveohtwo/internal/parity/trace"
	"github.com/codemonkeyking/sixfiveohtwo/internal/sound"
)

const (
	playBlocks     = 48
	playSteps      = 300
	timelineBlocks = 20
	timelineSteps  = 2000
	damagedCopies  = 200
	headers        = 5000

	monoTolerance   = 2
	stereoTolerance = 100
)

var rates = []uint64{1_023_000, 1000, 44100, 2_000_000, 10_000_000, 999_983}

type output struct{ samples []int16 }

func (o *output) WriteSamples(s []int16) error {
	o.samples = append(o.samples, s...)
	return nil
}

func (o *output) take() string {
	b, _ := binary.Append(nil, binary.LittleEndian, o.samples)
	n := len(o.samples)
	o.samples = o.samples[:0]
	return fmt.Sprintf("%d samples %016X", n, trace.Digest(trace.Basis, b))
}

func randomBytes(r *trace.Random, n uint64) []byte {
	b := make([]byte, n)
	for i := range b {
		b[i] = byte(r.Next() >> 32)
	}
	return b
}

// play stores, queues, resets and jumps at random, and calls after each step.
func play(s *sound.Renderer, hz, cycle uint64, r *trace.Random, after func(string)) {
	for range playSteps {
		if r.Below(100) == 0 {
			cycle -= min(cycle, r.Below(hz))
		} else {
			cycle += r.Below(hz/50 + 2)
		}
		v := r.Next()
		what := ""
		switch kind := v % 100; {
		case kind < 80:
			reg, value := uint8(v>>8%0x52), byte(v>>16)
			if reg == sound.RegSampleCommand {
				value = byte(v >> 16 % 5)
			}
			s.Store(cycle, reg, value)
			what = fmt.Sprintf("store %02X %02X", reg, value)
		case kind < 88:
			block := randomBytes(r, v>>8%900)
			s.Queue(cycle, block)
			what = fmt.Sprintf("queue %d", len(block))
		case kind < 93:
			data, size := randomBytes(r, v>>8%40000), int64(v>>32%40000)
			s.File(cycle, io.NopCloser(bytes.NewReader(data)), size)
			what = fmt.Sprintf("file %d of %d", size, len(data))
		case kind < 95:
			s.Reset(cycle)
			what = "reset"
		case kind < 96:
			s.Rebase(cycle)
			what = "rebase"
		default:
			s.Advance(cycle)
			what = "advance"
		}
		after(fmt.Sprintf("%d %s", cycle, what))
	}
}

func timeline(r *trace.Random, line func(string)) {
	t := &sound.Timeline{}
	cycle := uint64(0)
	for range timelineSteps {
		if r.Below(50) == 0 {
			cycle -= min(cycle, r.Below(100000))
		} else {
			cycle += r.Below(2000)
		}
		v := r.Next()
		what := ""
		switch v % 8 {
		case 0:
			gone := t.Set(cycle, byte(v>>8%8), uint16(v>>16))
			what = fmt.Sprintf("set %d", gone)
		case 1, 2:
			gone := t.Add(cycle, v>>8%3000)
			what = fmt.Sprintf("add %d", gone)
		case 3:
			if v>>8%4 == 0 {
				t.Clear(cycle)
				what = "clear"
			}
		case 4:
			t.File(cycle, v>>8%3000)
			what = "file"
		}
		line(fmt.Sprintf("%d %s: %d %v %v", cycle, what, t.Left(cycle), t.Busy(cycle), t.Playing(cycle)))
	}
}

func wav(r *trace.Random, line func(string)) {
	path := filepath.Join(os.TempDir(), fmt.Sprintf("go65-soundtrace-%d.wav", os.Getpid()))
	w, err := sound.CreateWAV(path)
	if err != nil {
		line(err.Error())
		return
	}
	s := sound.NewRenderer(int(rates[0]), 0, w)
	play(s, rates[0], 0, r, func(string) {})
	if err := w.Close(); err != nil {
		line(err.Error())
	}
	b, err := os.ReadFile(path)
	_ = os.Remove(path)
	line(fmt.Sprintf("%d bytes %016X %v", len(b), trace.Digest(trace.Basis, b), err == nil))
}

type memory struct{ *bytes.Reader }

func (memory) Close() error { return nil }

func scan(data []byte) string {
	m, err := sound.OpenMP3(memory{bytes.NewReader(data)})
	if err != nil {
		return err.Error()
	}
	return fmt.Sprintf("%d Hz %d bytes", m.Rate, m.Size)
}

func scans(data []byte, r *trace.Random, line func(string)) {
	line(scan(data))
	data = data[:min(len(data), 20000)]
	for range damagedCopies {
		copied := bytes.Clone(data)
		n := r.Below(4) + 1
		for range n {
			at := r.Below(uint64(len(copied)))
			copied[at] = byte(r.Next() >> 32)
		}
		line(scan(copied[r.Below(20)*r.Below(2) : uint64(len(copied))-r.Below(500)]))
	}
}

func headerScans(r *trace.Random, line func(string)) {
	for range headers {
		v := r.Next()
		head := []byte{0xff, 0xe0 | byte(v), byte(v >> 8), byte(v >> 16)}
		zeros := v >> 24 % 3
		data := append(make([]byte, zeros), bytes.Repeat(append(head, make([]byte, v>>32%1500)...), 3)...)
		line(scan(data))
	}
}

func writePCM(dir, path string) error {
	f, err := os.Open(path)
	if err != nil {
		return err
	}
	m, err := sound.OpenMP3(f)
	if err != nil {
		return f.Close() // refused, which the blocks compare
	}
	pcm, err := io.ReadAll(m)
	if cerr := m.Close(); err == nil {
		err = cerr
	}
	if err != nil {
		return err
	}
	return os.WriteFile(filepath.Join(dir, filepath.Base(path)+".pcm"), pcm, 0o644)
}

// mono reports the channel mode in the first frame of an MP3 file.
func mono(path string) (bool, error) {
	b, err := os.ReadFile(path)
	if err != nil {
		return false, err
	}
	for i := 0; i+4 <= len(b); i++ {
		if b[i] == 0xff && (b[i+1] == 0xfb || b[i+1] == 0xf3) {
			return b[i+3]>>6 == 3, nil
		}
	}
	return false, fmt.Errorf("%s: no frame", path)
}

func compare(dirs [2]string, paths []string) error {
	compared := 0
	for _, path := range paths {
		var pcm [2][]byte
		missing := 0
		for i, dir := range dirs {
			b, err := os.ReadFile(filepath.Join(dir, filepath.Base(path)+".pcm"))
			if os.IsNotExist(err) {
				missing++
			} else if err != nil {
				return err
			}
			pcm[i] = b
		}
		if missing == 2 {
			continue
		}
		if len(pcm[0]) != len(pcm[1]) {
			return fmt.Errorf("%s: %d bytes and %d", path, len(pcm[0]), len(pcm[1]))
		}
		one, err := mono(path)
		if err != nil {
			return err
		}
		allowed := stereoTolerance
		if one {
			allowed = monoTolerance
		}
		for at := 0; at < len(pcm[0]); at += 2 {
			a := int(int16(binary.LittleEndian.Uint16(pcm[0][at:])))
			b := int(int16(binary.LittleEndian.Uint16(pcm[1][at:])))
			if d := max(a-b, b-a); d > allowed {
				return fmt.Errorf("%s: sample %d is %d and %d, more than %d apart", path, at/2, a, b, allowed)
			}
		}
		compared++
	}
	if compared == 0 {
		return fmt.Errorf("no decoded files")
	}
	fmt.Printf("parity: decoded sound agrees within %d steps, stereo within %d (%d files)\n", monoTolerance, stereoTolerance, compared)
	return nil
}

func run() error {
	only := flag.String("block", "", "print the cases of this block in full")
	pcm := flag.String("pcm", "", "write what the files decode to into this directory")
	dirs := flag.String("compare", "", "two directories of -pcm, with a comma between")
	flag.Parse()
	if *dirs != "" {
		a, b, _ := strings.Cut(*dirs, ",")
		return compare([2]string{a, b}, flag.Args())
	}
	if *pcm != "" {
		for _, path := range flag.Args() {
			if err := writePCM(*pcm, path); err != nil {
				return err
			}
		}
		return nil
	}
	trace.Run(*only, func(t *trace.Trace) {
		for i := range playBlocks {
			t.Block(fmt.Sprintf("play %d", i), func(r *trace.Random, line func(string)) {
				hz := rates[i%len(rates)]
				start := r.Below(1_000_000)
				out := &output{}
				s := sound.NewRenderer(int(hz), start, out)
				play(s, hz, start, r, func(step string) { line(step + ": " + out.take()) })
			})
		}
		for i := range timelineBlocks {
			t.Block(fmt.Sprintf("timeline %d", i), timeline)
		}
		for i := range 3 {
			t.Block(fmt.Sprintf("wav %d", i), wav)
		}
		for _, path := range flag.Args() {
			t.Block("scan "+path, func(r *trace.Random, line func(string)) {
				data, err := os.ReadFile(path)
				if err != nil {
					line(err.Error())
					return
				}
				scans(data, r, line)
			})
		}
		t.Block("headers", headerScans)
	})
	return nil
}

func main() {
	if err := run(); err != nil {
		fmt.Fprintln(os.Stderr, "soundtrace:", err)
		os.Exit(1)
	}
}
