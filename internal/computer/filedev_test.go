package computer_test

import (
	"fmt"
	"io"
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/computer"
	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
)

// fakeFiles is a one-file FileDev that records what the port asks of it.
type fakeFiles struct {
	data    []byte
	wrote   []byte
	calls   []string
	closed  bool
	listed  bool
	failErr int

	take     io.ReadSeekCloser // what handle 2 hands over
	takeSize int64
}

func (f *fakeFiles) Take(h int) (io.ReadSeekCloser, int64, int) {
	if h != 2 {
		return nil, 0, 9
	}
	return f.take, f.takeSize, 0
}

func (f *fakeFiles) Seek(h int, at int64) int {
	f.note(fmt.Sprintf("seek %d %d", h, at))
	return f.failErr
}

func (f *fakeFiles) note(s string) { f.calls = append(f.calls, s) }

func (f *fakeFiles) Open(p string, mode int) (int, computer.FileInfo, int) {
	f.note("open " + p)
	if f.failErr != 0 {
		return 0, computer.FileInfo{}, f.failErr
	}
	return 2, computer.FileInfo{Dir: p == "dir", Size: 0x010203}, 0
}

func (f *fakeFiles) Read(h int, buf []byte) (int, int) {
	n := copy(buf, f.data)
	f.data = f.data[n:]
	return n, 0
}

func (f *fakeFiles) Write(h int, data []byte) int {
	f.wrote = append(f.wrote, data...)
	return 0
}

func (f *fakeFiles) Close(h int) int { f.closed = true; return 0 }
func (f *fakeFiles) CloseAll()       { f.note("closeall") }

func (f *fakeFiles) ReadDir(h int) (computer.FileInfo, bool, int) {
	if f.listed {
		return computer.FileInfo{}, false, 0
	}
	f.listed = true
	return computer.FileInfo{Name: "a.txt", Size: 7}, true, 0
}

func (f *fakeFiles) Chdir(p string) int  { f.note("cd " + p); return 0 }
func (f *fakeFiles) Mkdir(p string) int  { f.note("mkdir " + p); return 0 }
func (f *fakeFiles) Cwd() string         { return "/work" }
func (f *fakeFiles) Remove(p string) int { f.note("rm " + p); return 0 }

func (f *fakeFiles) Rename(src, dst string) int { f.note("mv " + src + " " + dst); return 0 }

func (f *fakeFiles) Stat(p string) (computer.FileInfo, int) {
	return computer.FileInfo{Size: 5, Mtime: 0x01020304}, 0
}

func put(m *computer.Computer, addr uint16, s string) {
	copy(m.CPU.Memory[addr:], s)
	m.CPU.Memory[addr+uint16(len(s))] = 0
}

func run(m *computer.Computer, cmd byte, path, buf uint16, count int) byte {
	c := m.CPU
	cpu.Store(c, computer.FilePath, byte(path))
	cpu.Store(c, computer.FilePath+1, byte(path>>8))
	cpu.Store(c, computer.FileBuf, byte(buf))
	cpu.Store(c, computer.FileBuf+1, byte(buf>>8))
	cpu.Store(c, computer.FileCnt, byte(count))
	cpu.Store(c, computer.FileCnt+1, byte(count>>8))
	cpu.Store(c, computer.FileCmd, cmd)
	return cpu.Load(c, computer.FileErr)
}

func TestFilePortWithoutDeviceIsENOSYS(t *testing.T) {
	m := newMachine(t)
	if e := run(m, computer.FOpen, 0x300, 0x400, 0); e != 38 {
		t.Fatalf("errno %d", e)
	}
	if v := cpu.Load(m.CPU, computer.FileCmd); v != 0 {
		t.Fatalf("FileCmd reads %02X", v)
	}
}

func TestFilePortUnknownCommand(t *testing.T) {
	m := newMachine(t)
	m.SetFileDev(&fakeFiles{})
	if e := run(m, 99, 0x300, 0x400, 0); e != 22 {
		t.Fatalf("errno %d", e)
	}
}

func TestFilePortOpenReportsEntry(t *testing.T) {
	m := newMachine(t)
	f := &fakeFiles{}
	m.SetFileDev(f)
	put(m, 0x300, "dir")
	if e := run(m, computer.FOpen, 0x300, 0x400, 0); e != 0 {
		t.Fatalf("errno %d", e)
	}
	c := m.CPU
	if cpu.Load(c, computer.FileHand) != 2 || cpu.Load(c, computer.FileDir) != 0x80 ||
		cpu.Load(c, computer.FileSize) != 3 || cpu.Load(c, computer.FileSize+1) != 2 || cpu.Load(c, computer.FileSize+2) != 1 {
		t.Fatal("open results")
	}
	f.failErr = 2
	cpu.Store(c, computer.FileDir, 0)
	if e := run(m, computer.FOpen, 0x300, 0x400, 0); e != 2 || cpu.Load(c, computer.FileHand) != 2 {
		t.Fatalf("failed open errno %d", e)
	}
}

func TestFilePortOpenPathWithoutNUL(t *testing.T) {
	m := newMachine(t)
	m.SetFileDev(&fakeFiles{})
	for i := range 300 {
		m.CPU.Memory[0x300+i] = 'x'
	}
	if e := run(m, computer.FOpen, 0x300, 0x400, 0); e != 2 {
		t.Fatalf("errno %d", e)
	}
}

func TestFilePortReadBlockAndROMDrop(t *testing.T) {
	m := newMachine(t)
	data := make([]byte, 300)
	for i := range data {
		data[i] = byte(i + 1)
	}
	m.SetFileDev(&fakeFiles{data: data})
	if e := run(m, computer.FRead, 0, 0x2000, 1000); e != 0 {
		t.Fatalf("errno %d", e)
	}
	if n := int(cpu.Load(m.CPU, computer.FileCnt)) | int(cpu.Load(m.CPU, computer.FileCnt+1))<<8; n != 256 {
		t.Fatalf("count %d", n)
	}
	if m.CPU.Memory[0x2000] != 1 || m.CPU.Memory[0x20ff] != 0 {
		t.Fatalf("buffer %d %d", m.CPU.Memory[0x2000], m.CPU.Memory[0x20ff])
	}
	run(m, computer.FRead, 0, 0x2000, 256)
	if n := cpu.Load(m.CPU, computer.FileCnt); n != 44 {
		t.Fatalf("second count %d", n)
	}
	before := m.CPU.Memory[0xf000]
	m.SetFileDev(&fakeFiles{data: []byte{0xaa, 0xbb}})
	run(m, computer.FRead, 0, 0xf000, 256)
	if m.CPU.Memory[0xf000] != before {
		t.Fatal("ROM written")
	}
}

func TestFilePortWriteCloseAndCloseAll(t *testing.T) {
	m := newMachine(t)
	f := &fakeFiles{}
	m.SetFileDev(f)
	copy(m.CPU.Memory[0x500:], "hello")
	if e := run(m, computer.FWrite, 0, 0x500, 5); e != 0 || string(f.wrote) != "hello" {
		t.Fatalf("errno %d wrote %q", e, f.wrote)
	}
	run(m, computer.FWrite, 0, 0x500, 1000)
	if len(f.wrote) != 5+256 {
		t.Fatalf("write cap: %d bytes", len(f.wrote))
	}
	if e := run(m, computer.FClose, 0, 0, 0); e != 0 || !f.closed {
		t.Fatalf("close errno %d", e)
	}
	if e := run(m, computer.FCloseAll, 0, 0, 0); e != 0 || f.calls[len(f.calls)-1] != "closeall" {
		t.Fatalf("close-all errno %d", e)
	}
}

func TestFilePortReadDirAndGetcwd(t *testing.T) {
	m := newMachine(t)
	m.SetFileDev(&fakeFiles{})
	run(m, computer.FReadDir, 0, 0x600, 0)
	if string(m.CPU.Memory[0x600:0x605]) != "a.txt" || m.CPU.Memory[0x605] != 0 || cpu.Load(m.CPU, computer.FileCnt) != 5 || cpu.Load(m.CPU, computer.FileSize) != 7 {
		t.Fatalf("entry %q", m.CPU.Memory[0x600:0x606])
	}
	run(m, computer.FReadDir, 0, 0x600, 0)
	if cpu.Load(m.CPU, computer.FileCnt) != 0 {
		t.Fatal("end of directory count")
	}
	run(m, computer.FGetcwd, 0, 0x700, 0)
	if string(m.CPU.Memory[0x700:0x706]) != "/work\x00" {
		t.Fatalf("cwd %q", m.CPU.Memory[0x700:0x706])
	}
}

func TestFilePortPathCommands(t *testing.T) {
	m := newMachine(t)
	f := &fakeFiles{}
	m.SetFileDev(f)
	put(m, 0x300, "a")
	put(m, 0x400, "b")
	for _, cmd := range []byte{computer.FChdir, computer.FMkdir, computer.FRemove, computer.FRename} {
		if e := run(m, cmd, 0x300, 0x400, 0); e != 0 {
			t.Fatalf("cmd %d errno %d", cmd, e)
		}
	}
	want := []string{"cd a", "mkdir a", "rm a", "mv a b"}
	for i, w := range want {
		if f.calls[i] != w {
			t.Fatalf("call %d %q want %q", i, f.calls[i], w)
		}
	}
	for i := range 256 {
		m.CPU.Memory[0x400+i] = 'x'
	}
	if e := run(m, computer.FRename, 0x300, 0x400, 0); e != 2 || len(f.calls) != 4 {
		t.Fatalf("unterminated rename errno %d", e)
	}
	for i := range 256 {
		m.CPU.Memory[0x300+i] = 'x'
	}
	if e := run(m, computer.FChdir, 0x300, 0x400, 0); e != 2 || len(f.calls) != 4 {
		t.Fatalf("unterminated path errno %d", e)
	}
}

func TestFilePortStatWritesTime(t *testing.T) {
	m := newMachine(t)
	m.SetFileDev(&fakeFiles{})
	put(m, 0x300, "a")
	if e := run(m, computer.FStat, 0x300, 0x400, 0); e != 0 {
		t.Fatalf("errno %d", e)
	}
	if got := m.CPU.Memory[0x400:0x404]; got[0] != 4 || got[1] != 3 || got[2] != 2 || got[3] != 1 {
		t.Fatalf("time % x", got)
	}
	if cpu.Load(m.CPU, computer.FileSize) != 5 {
		t.Fatal("size")
	}
}

func TestFilePortIsDevice(t *testing.T) {
	if !computer.IsDevice(computer.FileCmd) || !computer.IsDevice(computer.FileLast) || computer.IsDevice(0x08e0) {
		t.Fatal("IsDevice")
	}
}

func TestFilePortSeek(t *testing.T) {
	m := newMachine(t)
	c := m.CPU
	seek := func() byte {
		cpu.Store(c, computer.FileHand, 2)
		for i, b := range []byte{0x56, 0x34, 0x12} {
			cpu.Store(c, computer.FileSize+uint16(i), b)
		}
		cpu.Store(c, computer.FileCmd, computer.FSeek)
		return cpu.Load(c, computer.FileErr)
	}
	if e := seek(); e != 38 {
		t.Fatalf("without a root: errno %d", e)
	}
	f := &fakeFiles{}
	m.SetFileDev(f)
	if e := seek(); e != 0 || len(f.calls) != 1 || f.calls[0] != "seek 2 1193046" {
		t.Fatalf("errno %d, calls %q", e, f.calls)
	}
	f.failErr = 29
	if e := seek(); e != 29 {
		t.Fatalf("a failed seek: errno %d", e)
	}
}
