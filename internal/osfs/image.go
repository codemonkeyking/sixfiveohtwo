package osfs

import (
	"path"
	"path/filepath"

	"github.com/codemonkeyking/sixfiveohtwo/internal/assemble"
	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
)

// The load image the shell's 6502 loader reads (ADR 0108). A plain image is
// a load address and bytes. An extended image is $FFFF, the load address, the
// length, the entry, the bytes, a segment count, and per segment its number,
// length and bytes, all lengths and addresses little-endian.

// ImageStage is the path the shell opens to read the image the host staged.
const ImageStage = "/dev/image"

// stageFile builds or names the image of the file at abs for the shell's
// loader: a source is built on the host and staged, a binary is named by its
// path in the root.
func (f *FS) stageFile(c *cpu.CPU, abs string) (uint16, Errno, string) {
	var (
		body []byte
		e    Errno
		msg  string
	)
	switch path.Ext(abs) {
	case ".asm":
		body, e, msg = f.stageAsm(c, abs)
	case ".c":
		body, e, msg = f.stageC(abs)
	default:
		return 0, EIMAGE, abs
	}
	if e != OK {
		return 0, e, msg
	}
	f.staged = body
	return 0, EIMAGE, ImageStage
}

// stageC compiles the C source at abs into a plain image.
func (f *FS) stageC(abs string) ([]byte, Errno, string) {
	if f.Compile == nil {
		return nil, ENOEXEC, "no C compiler"
	}
	body, err := f.Compile(filepath.Join(f.hostDir, filepath.FromSlash(rel(abs))))
	if err != nil {
		return nil, ENOEXEC, err.Error()
	}
	return body, OK, ""
}

// stageAsm assembles the source at abs over a scratch copy of c's memory and
// turns what it wrote into an image. Two runs over opposite fills tell the
// written bytes (equal in both) from the rest; bytes between the first and
// last written one that the source did not write keep what c holds.
func (f *FS) stageAsm(c *cpu.CPU, abs string) ([]byte, Errno, string) {
	a, b := cpu.New(), cpu.New()
	a.Memory = c.Memory
	for i := range b.Memory {
		b.Memory[i] = ^c.Memory[i]
	}
	origin, segs, e, msg := f.assembleInto(a, abs)
	if e != OK {
		return nil, e, msg
	}
	if _, _, e, msg = f.assembleInto(b, abs); e != OK {
		return nil, e, msg
	}
	lo, hi := -1, -1
	for i := range a.Memory {
		if a.Memory[i] == b.Memory[i] {
			if lo < 0 {
				lo = i
			}
			hi = i
		}
	}
	if lo < 0 {
		return nil, ENOEXEC, "not an executable"
	}
	return BuildImage(lo, a.Memory[lo:hi+1], int(origin), segs), OK, ""
}

// BuildImage returns the image that loads main at load, enters at entry and
// places segs in their overlay slots. Without segments and with the entry at
// the load address it is a plain image.
func BuildImage(load int, main []byte, entry int, segs []assemble.Segment) []byte {
	if len(segs) == 0 && entry == load {
		return append([]byte{byte(load), byte(load >> 8)}, main...)
	}
	out := []byte{0xff, 0xff, byte(load), byte(load >> 8), byte(len(main)), byte(len(main) >> 8), byte(entry), byte(entry >> 8)}
	out = append(out, main...)
	out = append(out, byte(len(segs)))
	for _, seg := range segs {
		out = append(out, byte(seg.N), byte(len(seg.Bytes)), byte(len(seg.Bytes)>>8))
		out = append(out, seg.Bytes...)
	}
	return out
}
