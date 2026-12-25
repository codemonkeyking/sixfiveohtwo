// Package trace is what the parity programs share (ADR 0133): a generator, a
// digest, and the printing of blocks of cases. crates/trace is the same in
// Rust.
package trace

import (
	"bufio"
	"fmt"
	"os"
)

// Random is splitmix64.
type Random struct{ State uint64 }

func (r *Random) Next() uint64 {
	r.State += 0x9e3779b97f4a7c15
	z := r.State
	z = (z ^ z>>30) * 0xbf58476d1ce4e5b9
	z = (z ^ z>>27) * 0x94d049bb133111eb
	return z ^ z>>31
}

func (r *Random) Below(n uint64) uint64 { return r.Next() % n }

const (
	Basis = 0xcbf29ce484222325
	Prime = 0x100000001b3
)

// Digest is 64-bit FNV-1a.
func Digest(h uint64, data []byte) uint64 {
	for _, b := range data {
		h = (h ^ uint64(b)) * Prime
	}
	return h
}

// Trace collects the cases of the blocks. With Only set it prints that block
// in full; otherwise it prints a digest of each.
type Trace struct {
	Out  *bufio.Writer
	Only string
	N    int
}

// Printf keeps quiet about errors: the writer remembers the first, and Run
// asks for it at the end.
func (t *Trace) Printf(format string, args ...any) {
	_, _ = fmt.Fprintf(t.Out, format, args...)
}

// Block runs f unless another block was asked for. The generator is seeded
// by the name, so a block gives the same cases by itself.
func (t *Trace) Block(name string, f func(r *Random, line func(string))) {
	if t.Only != "" && t.Only != name {
		return
	}
	t.N++
	h := uint64(Basis)
	f(&Random{Digest(Basis, []byte(name))}, func(s string) {
		if t.Only != "" {
			t.Printf("%s\n", s)
		}
		h = Digest(h, []byte(s+"\n"))
	})
	if t.Only == "" {
		t.Printf("%s: %016X\n", name, h)
	}
}

// Run lets f trace its blocks to standard output, and ends with the line that
// the comparison asks for, so that a trace cut short is not taken for a whole
// one.
func Run(only string, f func(t *Trace)) {
	t := &Trace{Out: bufio.NewWriter(os.Stdout), Only: only}
	f(t)
	if only == "" {
		t.Printf("end: %d blocks\n", t.N)
	}
	if err := t.Out.Flush(); err != nil {
		fmt.Fprintln(os.Stderr, "trace:", err)
		os.Exit(1)
	}
}
