package computer

import "io"

// The file device (ADR 0099) lets any program run file operations on the
// mounted root. Set the registers, then store a command to FileCmd; the
// command runs at once, adds no cycles, and leaves the CPU registers alone.
// FileErr then reads 0 or the Linux errno.
//
// Paths are NUL-terminated strings in main memory at FilePath. Data moves
// between the file and main memory at FileBuf, at most FileBlock bytes a
// command; bytes aimed at the I/O page and ROM are dropped as a store is.
const (
	FileBase = 0x08c0
	FileCmd  = 0x08c0 // store: run a command; load: $00
	FileErr  = 0x08c1 // result: 0 or errno
	FileHand = 0x08c2 // handle in and out
	FileMode = 0x08c3 // open mode: 0 read, 1 write, 2 append
	FilePath = 0x08c4 // path pointer lo (hi at $08C5)
	FileBuf  = 0x08c6 // buffer pointer lo (hi at $08C7)
	FileCnt  = 0x08c8 // byte count lo (hi at $08C9)
	FileDir  = 0x08ca // result: $80 for a directory
	FileSize = 0x08cb // result: size, 3 bytes little-endian; position for FSeek
	FileLast = 0x08cf

	FileBlock = 256

	FOpen     = 1
	FRead     = 2
	FWrite    = 3
	FClose    = 4
	FCloseAll = 5
	FReadDir  = 6
	FChdir    = 7
	FMkdir    = 8
	FGetcwd   = 9
	FRemove   = 10
	FRename   = 11
	FStat     = 12
	FSeek     = 13 // the next read starts at FileSize

	fileEINVAL = 22
	fileENOSYS = 38
	fileENOENT = 2
)

// FileInfo describes a file or directory entry.
type FileInfo struct {
	Name  string
	Dir   bool
	Size  int64
	Mtime int64 // Unix seconds
}

// FileDev is the host side of the file port, served by the mounted root.
// Every method returns an errno, 0 for success.
type FileDev interface {
	Open(path string, mode int) (h int, info FileInfo, errno int)
	Read(h int, buf []byte) (n int, errno int)
	Write(h int, data []byte) int
	Seek(h int, at int64) int
	Close(h int) int
	CloseAll()
	ReadDir(h int) (info FileInfo, ok bool, errno int)
	Chdir(path string) int
	Mkdir(path string) int
	Cwd() string
	Remove(path string) int
	Rename(src, dst string) int
	Stat(path string) (info FileInfo, errno int)
	// Take hands over the open file h, with the bytes left in it, and frees
	// the handle.
	Take(h int) (file io.ReadSeekCloser, left int64, errno int)
}

// SetFileDev wires the port to d, or unwires it when d is nil.
func (m *Computer) SetFileDev(d FileDev) { m.fdev = d }

func (m *Computer) fileLoad(addr uint16) (byte, bool) {
	if addr < FileBase || addr > FileLast {
		return 0, false
	}
	if addr == FileCmd {
		return 0, true
	}
	return m.freg[addr-FileBase], true
}

func (m *Computer) fileStore(addr uint16, value byte) bool {
	if addr < FileBase || addr > FileLast {
		return false
	}
	if addr == FileCmd {
		m.fileRun(value)
		return true
	}
	m.freg[addr-FileBase] = value
	return true
}

func (m *Computer) fword(addr uint16) uint16 {
	i := addr - FileBase
	return uint16(m.freg[i]) | uint16(m.freg[i+1])<<8
}

func (m *Computer) fset(addr uint16, v int) {
	i := addr - FileBase
	m.freg[i], m.freg[i+1] = byte(v), byte(v>>8)
}

// fstring reads the NUL-terminated string at addr, or false when no NUL
// ends it within FileBlock bytes.
func (m *Computer) fstring(addr uint16) (string, bool) {
	mem := &m.CPU.Memory
	for i := range FileBlock {
		if mem[addr+uint16(i)] == 0 {
			b := make([]byte, i)
			for j := range b {
				b[j] = mem[addr+uint16(j)]
			}
			return string(b), true
		}
	}
	return "", false
}

// fput stores b at addr in main memory, dropping bytes in the I/O page and ROM.
func (m *Computer) fput(addr uint16, b []byte) {
	for i, v := range b {
		a := addr + uint16(i)
		if !Protected(a) {
			m.CPU.Memory[a] = v
		}
	}
}

func (m *Computer) fputString(addr uint16, s string) {
	if len(s) > FileBlock-1 {
		s = s[:FileBlock-1]
	}
	m.fput(addr, append([]byte(s), 0))
}

func (m *Computer) finfo(info FileInfo) {
	m.freg[FileDir-FileBase] = 0
	if info.Dir {
		m.freg[FileDir-FileBase] = 0x80
	}
	size := min(info.Size, 0xffffff)
	for i := range 3 {
		m.freg[FileSize-FileBase+uint16(i)] = byte(size >> (8 * i))
	}
}

func (m *Computer) fileRun(cmd byte) {
	m.freg[FileErr-FileBase] = 0
	err := m.fileDo(cmd)
	m.freg[FileErr-FileBase] = byte(err)
}

func (m *Computer) fileDo(cmd byte) int {
	d := m.fdev
	if d == nil {
		return fileENOSYS
	}
	h := int(m.freg[FileHand-FileBase])
	buf := m.fword(FileBuf)
	switch cmd {
	case FOpen:
		p, ok := m.fstring(m.fword(FilePath))
		if !ok {
			return fileENOENT
		}
		nh, info, e := d.Open(p, int(m.freg[FileMode-FileBase]))
		if e == 0 {
			m.freg[FileHand-FileBase] = byte(nh)
			m.finfo(info)
		}
		return e
	case FRead:
		data := make([]byte, min(int(m.fword(FileCnt)), FileBlock))
		n, e := d.Read(h, data)
		if e == 0 {
			m.fput(buf, data[:n])
			m.fset(FileCnt, n)
		}
		return e
	case FWrite:
		n := min(int(m.fword(FileCnt)), FileBlock)
		data := make([]byte, n)
		for i := range data {
			data[i] = m.CPU.Memory[buf+uint16(i)]
		}
		return d.Write(h, data)
	case FSeek:
		i := FileSize - FileBase
		return d.Seek(h, int64(m.freg[i])|int64(m.freg[i+1])<<8|int64(m.freg[i+2])<<16)
	case FClose:
		return d.Close(h)
	case FCloseAll:
		d.CloseAll()
		return 0
	case FReadDir:
		info, ok, e := d.ReadDir(h)
		if e != 0 {
			return e
		}
		m.fset(FileCnt, 0)
		if ok {
			m.fputString(buf, info.Name)
			m.fset(FileCnt, len(info.Name))
			m.finfo(info)
		}
		return 0
	case FGetcwd:
		m.fputString(buf, d.Cwd())
		return 0
	case FChdir, FMkdir, FRemove, FStat, FRename:
		p, ok := m.fstring(m.fword(FilePath))
		if !ok {
			return fileENOENT
		}
		return m.filePathCmd(d, cmd, p, buf)
	}
	return fileEINVAL
}

func (m *Computer) filePathCmd(d FileDev, cmd byte, p string, buf uint16) int {
	switch cmd {
	case FChdir:
		return d.Chdir(p)
	case FMkdir:
		return d.Mkdir(p)
	case FRemove:
		return d.Remove(p)
	case FRename:
		dst, ok := m.fstring(buf)
		if !ok {
			return fileENOENT
		}
		return d.Rename(p, dst)
	}
	info, e := d.Stat(p)
	if e == 0 {
		m.finfo(info)
		t := info.Mtime
		m.fput(buf, []byte{byte(t), byte(t >> 8), byte(t >> 16), byte(t >> 24)})
	}
	return e
}
