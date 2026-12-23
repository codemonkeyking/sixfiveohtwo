package osfs

import (
	"bufio"
	"io"
	"os"
	"path"
	"strings"
)

// Redirect and pipe files (ADR 0068) sit outside the four program handles.
// Output and input are each one file at most. A pipe file is a host
// temporary file outside the mounted root: one stage writes it, and the
// next stage reads it.

const (
	cr  = 0x0d
	lf  = 0x0a
	eot = 0x04
)

type redirect struct {
	outFile *os.File
	out     *bufio.Writer
	outPipe bool
	inFile  *os.File
	in      *bufio.Reader
	inPipe  bool
	pending string // pipe file the last stage wrote, waiting to be read
}

// Remove deletes one file inside the root. A directory is refused.
func (f *FS) Remove(p string) Errno {
	abs := f.Resolve(p)
	if abs == devDir {
		return EISDIR
	}
	if isDevPath(abs) {
		return EACCES
	}
	info, e := f.stat(abs)
	if e != OK {
		return e
	}
	if info.IsDir() {
		return EISDIR
	}
	return errno(f.root.Remove(rel(abs)))
}

// Stat describes the file or directory p, with its modification time in
// seconds (ADR 0095). Everything under /dev reports time 0.
func (f *FS) Stat(p string) (Entry, Errno) {
	abs := f.Resolve(p)
	if abs == devDir || isDevPath(abs) {
		return Entry{Name: path.Base(abs), Dir: abs == devDir}, OK
	}
	info, e := f.stat(abs)
	if e != OK {
		return Entry{}, e
	}
	return Entry{Name: info.Name(), Dir: info.IsDir(), Size: info.Size(), Mtime: info.ModTime().Unix()}, OK
}

// Rename moves src to dst inside the root (ADR 0085). When dst is a
// directory, src moves into it and keeps its name. A file at dst is
// replaced unless src is a directory. /dev, the root itself, and a
// directory moving into itself are refused before anything changes.
func (f *FS) Rename(src, dst string) Errno {
	from, to := f.Resolve(src), f.Resolve(dst)
	if isDevPath(from) || isDevPath(to) || from == "/" {
		return EACCES
	}
	info, e := f.stat(from)
	if e != OK {
		return e
	}
	if target, e := f.stat(to); e == OK {
		switch {
		case target.IsDir():
			to = path.Join(to, path.Base(from))
		case info.IsDir():
			return EISDIR
		}
	}
	if info.IsDir() && (to == from || strings.HasPrefix(to, from+"/")) {
		return EACCES
	}
	if to == from {
		return OK
	}
	return errno(f.root.Rename(rel(from), rel(to)))
}

// RedirectIn takes key input from the file p.
func (f *FS) RedirectIn(p string) Errno {
	abs := f.Resolve(p)
	if isDevPath(abs) {
		e := devRedirect(abs, "stdin")
		if e == OK && device(abs) == "null" {
			f.closeIn()
			f.red.in = bufio.NewReader(strings.NewReader(""))
		}
		return e
	}
	info, e := f.stat(abs)
	if e != OK {
		return e
	}
	if info.IsDir() {
		return EISDIR
	}
	file, err := f.root.Open(rel(abs))
	if err != nil {
		return errno(err)
	}
	f.closeIn()
	f.red.inFile, f.red.in = file, bufio.NewReader(file)
	return OK
}

// isOutput reports whether info is the file the current stage writes to with
// `>`, under any name. Reading it would feed a command its own output, which
// never ends (ADR 0128).
func (f *FS) isOutput(info os.FileInfo) bool {
	if f.red.outFile == nil {
		return false
	}
	out, err := f.red.outFile.Stat()
	return err == nil && os.SameFile(out, info)
}

// RedirectOut creates or truncates p and sends output there.
func (f *FS) RedirectOut(p string) Errno {
	abs := f.Resolve(p)
	if isDevPath(abs) {
		e := devRedirect(abs, "stdout")
		if e == OK && device(abs) == "null" {
			f.closeOut()
			f.red.out = bufio.NewWriter(io.Discard)
		}
		return e
	}
	if info, e := f.stat(abs); e == OK && info.IsDir() {
		return EISDIR
	}
	file, err := f.root.OpenFile(rel(abs), os.O_WRONLY|os.O_CREATE|os.O_TRUNC, 0o644)
	if err != nil {
		return errno(err)
	}
	f.closeOut()
	f.red.outFile, f.red.out = file, bufio.NewWriter(file)
	return OK
}

// PipeOut sends output to a new pipe file in TempDir (the system temporary
// directory when empty).
func (f *FS) PipeOut() Errno {
	file, err := os.CreateTemp(f.TempDir, "go65-pipe-*")
	if err != nil {
		return EIO
	}
	f.closeOut()
	f.red.outFile, f.red.out, f.red.outPipe = file, bufio.NewWriter(file), true
	return OK
}

// PipeIn takes input from the pipe file the previous stage wrote.
func (f *FS) PipeIn() Errno {
	if f.red.pending == "" {
		return EBADF
	}
	file, err := os.Open(f.red.pending)
	if err != nil {
		return EIO
	}
	f.closeIn()
	f.red.inFile, f.red.in, f.red.inPipe = file, bufio.NewReader(file), true
	f.red.pending = ""
	return OK
}

// StageDone ends one pipeline stage: it closes the program handles and the
// stage's input and output. A pipe file the stage wrote waits for the next
// stage; a pipe file it read is deleted.
func (f *FS) StageDone() {
	f.closeHandles()
	f.closeIn()
	if f.red.outPipe && f.red.outFile != nil {
		name := f.red.outFile.Name()
		f.dropPending()
		f.red.pending = name
		f.closeOut()
		return
	}
	f.closeOut()
}

// Redirects reports whether output and input are redirected.
func (f *FS) Redirects() (out, in bool) {
	return f.red.out != nil, f.red.in != nil
}

// Put appends one output byte, Return as LF. Without a redirect it is dropped.
func (f *FS) Put(b byte) {
	if f.red.out == nil {
		return
	}
	if b == cr {
		b = lf
	}
	_ = f.red.out.WriteByte(b)
}

// Get returns the next input byte, LF as Return, and $04 at the end.
func (f *FS) Get() byte {
	if f.red.in == nil {
		return eot
	}
	b, err := f.red.in.ReadByte()
	if err != nil {
		return eot
	}
	if b == lf {
		return cr
	}
	return b
}

func (f *FS) closeOut() {
	r := &f.red
	if r.out == nil {
		return
	}
	_ = r.out.Flush()
	if r.outFile == nil {
		r.out = nil
		return
	}
	_ = r.outFile.Close()
	if r.outPipe && r.pending != r.outFile.Name() {
		// An unfinished pipe stage: nobody will read it.
		_ = os.Remove(r.outFile.Name())
	}
	r.outFile, r.out, r.outPipe = nil, nil, false
}

func (f *FS) closeIn() {
	r := &f.red
	if r.inFile == nil {
		r.in = nil
		return
	}
	_ = r.inFile.Close()
	if r.inPipe {
		_ = os.Remove(r.inFile.Name())
	}
	r.inFile, r.in, r.inPipe = nil, nil, false
}

func (f *FS) dropPending() {
	if f.red.pending != "" {
		_ = os.Remove(f.red.pending)
		f.red.pending = ""
	}
}

// endRedirects closes every redirect and deletes every pipe file.
func (f *FS) endRedirects() {
	f.closeIn()
	f.closeOut()
	f.dropPending()
}
