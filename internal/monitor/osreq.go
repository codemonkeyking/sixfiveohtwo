package monitor

import (
	"fmt"
	pathpkg "path"
	"strings"

	"github.com/codemonkeyking/sixfiveohtwo/internal/computer"
	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
	"github.com/codemonkeyking/sixfiveohtwo/internal/osfs"
)

// OS syscall requests (ADR 0065). The shell ROM's syscall stubs store one
// of these at $93 and call YIELD; arguments and results sit in zero page
// $A0-$AF and data in IOBUF.
const (
	ReqOpenFile = 13
	ReqRead     = 14
	ReqWriteFD  = 15
	ReqClose    = 16
	ReqReadDir  = 17
	ReqChdir    = 18
	ReqMkdir    = 19
	ReqGetcwd   = 20
	ReqExec     = 21
	ReqScreen   = 22
	// ReqShellExit ends the session from the shell's exit built-in.
	ReqShellExit = 23
	// ReqLoad loads a file by path for mon, without running it.
	ReqLoad = 24
	// ReqRemove deletes one file (SYSREMOVE, ADR 0068).
	ReqRemove = 26
	// ReqLine checks a typed line, opens its first stage's < > and pipe
	// files, and leaves that stage's command in LINE (ADR 0068).
	ReqLine = 27
	// ReqStageDone ends one stage and sets up the next, if any.
	ReqStageDone = 28
	// ReqRename moves PATHPTR to the path in IOBUF (SYSRENAME, ADR 0085).
	ReqRename = 29
	// ReqStat describes PATHPTR: size, directory flag, and the modification
	// time in seconds as four bytes at IOBUF (SYSSTAT, ADR 0095).
	ReqStat = 30
	// ReqQueue appends the line at PATHPTR to the commands the shell runs
	// when the program returns (SYSQUEUE, ADR 0095).
	ReqQueue = 31

	// Shell is the OS shell's cold entry (rom/shell.asm).
	Shell = 0xda1e
	// ShellAbort prints the reason in IOBUF and prompts again.
	ShellAbort = 0xda21
	// ShellWarm prompts again; the monitor's X and Q land here when a root
	// is mounted.
	ShellWarm = 0xda24

	osPath   = 0xa0
	osFD     = 0xa2
	osMode   = 0xa3
	osCount  = 0xa4
	osErrno  = 0xa6
	osDFlag  = 0xa7
	osSize   = 0xa8
	osEntry  = 0xab
	osExit   = 0xad
	osIOBuf  = 0x0400
	osCwdBuf = 0x0500
	closeAll = 0xff
)

// Port is the machine side of the standard-I/O port; *computer.Computer
// provides it.
type Port interface {
	SetStdIO(s computer.StdIO)
	ClearHold()
	SetHold(on bool)
	StdStatus() byte
}

// outRedirected reports whether CHROUT and COUT write to a file now.
func (h *Host) outRedirected() bool {
	return h.port != nil && h.port.StdStatus()&computer.StdOut != 0
}

// WithPort wires the standard-I/O port to the mounted root, if any.
func WithPort(p Port) Option {
	return func(h *Host) { h.port = p }
}

// wirePort connects the port once options are applied.
func (h *Host) wirePort() {
	if h.port != nil && h.fs != nil {
		h.port.SetStdIO(h.fs)
		h.fs.Screen = h.screenWrite
		h.fs.PutBank = h.putBank
	}
}

// putBank writes bytes into aux bank n at an offset, for overlay segments.
func (h *Host) putBank(n, offset int, b []byte) bool {
	if h.bank == nil || offset+len(b) > 1<<16 {
		return false
	}
	bank := h.bank(n)
	if bank == nil {
		return false
	}
	copy(bank[offset:], b)
	return true
}

// screenWrite draws one character on the screen for /dev/stdout and
// /dev/stderr: it runs COUT with the hold bit on, so redirection is
// bypassed, and then restores the registers, PC and the hold bit.
func (h *Host) screenWrite(b byte) {
	c := h.CPU
	a, x, y, sp, pc := c.A, c.X, c.Y, c.S, c.PC
	fc, fz, fi, fd, fv, fn := c.C, c.Z, c.I, c.D, c.V, c.N
	was := h.port.StdStatus()&computer.StdHold != 0
	h.port.SetHold(true)
	c.A = b
	computer.CallFromMemory(c, COUT, h.hosted())
	h.port.SetHold(was)
	c.A, c.X, c.Y, c.S, c.PC = a, x, y, sp, pc
	c.C, c.Z, c.I, c.D, c.V, c.N = fc, fz, fi, fd, fv, fn
}

func (h *Host) clearHold() {
	if h.port != nil {
		h.port.ClearHold()
	}
}

// WithFS gives the session a mounted root for the OS syscalls.
func WithFS(fs *osfs.FS) Option {
	return func(h *Host) { h.fs = fs }
}

// WithStart starts the session at pc instead of the monitor, such as
// Shell for go65 -root.
func WithStart(pc uint16) Option {
	return func(h *Host) { h.CPU.PC = pc }
}

func (h *Host) setFull(on bool) {
	if h.full == on {
		return
	}
	h.full = on
	if h.Screen == nil {
		return
	}
	if on {
		h.Screen.Enter()
	} else {
		h.Screen.Leave()
	}
}

// cString reads the NUL-terminated string at addr (at most 255 bytes).
func cString(c *cpu.CPU, addr uint16) string {
	var b []byte
	for i := 0; i < 255; i++ {
		ch := c.Memory[addr+uint16(i)]
		if ch == 0 {
			break
		}
		b = append(b, ch)
	}
	return string(b)
}

// terminated reads the C string at addr when a NUL ends it within 256
// bytes.
func terminated(c *cpu.CPU, addr uint16) (string, bool) {
	for i := range 256 {
		if c.Memory[addr+uint16(i)] == 0 {
			return string(c.Memory[addr : addr+uint16(i)]), true
		}
	}
	return "", false
}

// putString writes s and a NUL at addr, cut to 255 bytes.
func putString(c *cpu.CPU, addr uint16, s string) {
	if len(s) > 255 {
		s = s[:255]
	}
	for i := 0; i < len(s); i++ {
		c.Memory[addr+uint16(i)] = s[i]
	}
	c.Memory[addr+uint16(len(s))] = 0
}

func putEntry(c *cpu.CPU, e osfs.Entry) {
	c.Memory[osDFlag] = 0
	if e.Dir {
		c.Memory[osDFlag] = 0x80
	}
	size := e.Size
	if size > 0xffffff {
		size = 0xffffff
	}
	c.Memory[osSize] = byte(size)
	c.Memory[osSize+1] = byte(size >> 8)
	c.Memory[osSize+2] = byte(size >> 16)
}

func setCount(c *cpu.CPU, n int) {
	c.Memory[osCount] = byte(n)
	c.Memory[osCount+1] = byte(n >> 8)
}

// serviceOS performs one syscall and stores ERRNO.
func (h *Host) serviceOS(req byte) {
	c := h.CPU
	if req == ReqScreen {
		h.setFull(c.Memory[osMode] != 0)
		c.Memory[osErrno] = 0
		return
	}
	if req == ReqLine {
		c.Memory[osErrno] = byte(h.serviceLine())
		return
	}
	if req == ReqQueue {
		c.Memory[osErrno] = byte(h.serviceQueue())
		return
	}
	if req == ReqStageDone {
		c.Memory[osErrno] = byte(h.serviceStageDone())
		return
	}
	if h.fs == nil {
		c.Memory[osErrno] = byte(osfs.ENOSYS)
		return
	}
	path := cString(c, wordAt(c, osPath))
	fd := int(c.Memory[osFD])
	var e osfs.Errno
	switch req {
	case ReqOpenFile:
		var h2 int
		var entry osfs.Entry
		h2, entry, e = h.fs.OpenFile(path, int(c.Memory[osMode]))
		if e == osfs.OK {
			c.Memory[osFD] = byte(h2)
			putEntry(c, entry)
		}
	case ReqRead:
		buf := make([]byte, osfs.BlockSize)
		var n int
		n, e = h.fs.Read(fd, buf)
		copy(c.Memory[osIOBuf:], buf[:n])
		setCount(c, n)
	case ReqWriteFD:
		n := int(wordAt(c, osCount))
		if n > osfs.BlockSize {
			n = osfs.BlockSize
		}
		e = h.fs.Write(fd, c.Memory[osIOBuf:osIOBuf+n])
	case ReqClose:
		if fd == closeAll {
			h.endProgram()
			h.pipe = nil
			h.fs.CloseAll()
			h.clearHold()
		} else {
			e = h.fs.CloseHandle(fd)
		}
	case ReqReadDir:
		var entry osfs.Entry
		var ok bool
		entry, ok, e = h.fs.ReadDir(fd)
		setCount(c, 0)
		if e == osfs.OK && ok {
			putString(c, osIOBuf, entry.Name)
			setCount(c, len(entry.Name))
			putEntry(c, entry)
		}
	case ReqChdir:
		e = h.fs.Chdir(path)
	case ReqMkdir:
		e = h.fs.Mkdir(path)
	case ReqRemove:
		e = h.fs.Remove(path)
	case ReqRename:
		e = osfs.ENOENT
		if dst, ok := terminated(c, osIOBuf); ok {
			e = h.fs.Rename(path, dst)
		}
	case ReqStat:
		var entry osfs.Entry
		entry, e = h.fs.Stat(path)
		if e == osfs.OK {
			putEntry(c, entry)
			for i := 0; i < 4; i++ {
				c.Memory[osIOBuf+uint16(i)] = byte(entry.Mtime >> (8 * i))
			}
		}
	case ReqGetcwd:
		putString(c, osCwdBuf, h.fs.Cwd())
	case ReqLoad:
		var entry uint16
		var msg string
		entry, e, msg = h.fs.Load(c, path)
		if e == osfs.OK {
			c.Memory[osEntry] = byte(entry)
			c.Memory[osEntry+1] = byte(entry >> 8)
			if h.title != nil {
				base := pathpkg.Base(path)
				h.title(strings.TrimSuffix(base, pathpkg.Ext(base)))
			}
		} else {
			putString(c, osIOBuf, msg)
		}
	case ReqExec:
		var entry uint16
		var msg string
		entry, e, msg = h.fs.Exec(c, path)
		if e == osfs.OK {
			c.Memory[osEntry] = byte(entry)
			c.Memory[osEntry+1] = byte(entry >> 8)
			base := pathpkg.Base(path)
			h.prog = path
			if h.title != nil {
				h.title(strings.TrimSuffix(base, pathpkg.Ext(base)))
			}
			if h.hooks != nil {
				h.hooks.Start(c.Cycles)
			}
		} else {
			putString(c, osIOBuf, msg)
			h.dropPipe()
		}
	}
	c.Memory[osErrno] = byte(e)
}

// stepProgram handles a stop other than a key wait while a /bin or path
// program runs. BRK ends a frame, as under RUN: show the page, pace the
// clock, latch a pending key, and go on after the BRK. Ctrl+C or any other
// stop returns to the shell prompt. It returns false when pump should
// return: no key is queued and pump must not wait.
func (h *Host) stepProgram(result cpu.Result, wait bool) bool {
	c := h.CPU
	if result.Stop != "brk" {
		h.stopProgram(fmt.Sprintf("stopped at $%04X (%s)", c.PC, result.Stop))
		return true
	}
	if h.hooks != nil {
		h.hooks.Sync(c.Cycles)
	}
	if (h.full || h.always) && h.Screen != nil {
		h.Screen.Paint(c)
	}
	k, ready, halt := h.pollKey()
	if halt || h.hooks != nil && h.hooks.Break() {
		h.stopProgram("interrupted")
		return true
	}
	if ready {
		FillKey(c, k)
		return true
	}
	return wait
}

// stopProgram abandons the running program and resumes the shell at its
// abort entry, which prints "<name>: <reason>" and prompts again.
func (h *Host) stopProgram(reason string) {
	putString(h.CPU, osIOBuf, h.prog+": "+reason)
	h.endProgram()
	h.CPU.PC = ShellAbort
}

// endProgram forgets the running program, if any, and tells the hooks.
func (h *Host) endProgram() {
	if h.prog != "" && h.hooks != nil {
		h.hooks.Done()
	}
	h.prog = ""
}
