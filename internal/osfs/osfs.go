// Package osfs is the host side of the OS shell's file system (ADR 0065):
// one host directory mounted as /, a current directory, and a small table
// of open files and directory listings. Every host access goes through
// os.Root, so no path, ".." or symlink included, reaches outside the mount.
package osfs

import (
	"errors"
	"fmt"
	"io"
	"io/fs"
	"os"
	"path"
	"path/filepath"
	"sort"
	"strings"
	"syscall"
	"time"

	"github.com/codemonkeyking/sixfiveohtwo/internal/assemble"
	"github.com/codemonkeyking/sixfiveohtwo/internal/computer"
	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
)

// Errno is a Linux-style error number reported to 6502 code.
type Errno byte

const (
	OK      Errno = 0
	ENOENT  Errno = 2
	EIO     Errno = 5
	ENOEXEC Errno = 8
	EBADF   Errno = 9
	EACCES  Errno = 13
	EBUSY   Errno = 16
	EEXIST  Errno = 17
	ENOTDIR Errno = 20
	EISDIR  Errno = 21
	EINVAL  Errno = 22
	EMFILE  Errno = 24
	EFBIG   Errno = 27
	ESPIPE  Errno = 29
	ENOSYS  Errno = 38
	// EBUILD tells the shell that a source file must be built by run (ADR
	// 0100). It is not a Linux error.
	EBUILD Errno = 200
	// EIMAGE tells the shell that the host found an image: its path is the
	// message, and the shell's 6502 loader reads it (ADR 0108). It is not a
	// Linux error.
	EIMAGE Errno = 201
)

// Open modes.
const (
	ModeRead   = 0
	ModeWrite  = 1
	ModeAppend = 2
)

// Handles is the number of files or listings open at once.
const Handles = 4

// BlockSize is the most bytes one read or write moves.
const BlockSize = 256

// Entry is one directory entry or the result of opening a path.
type Entry struct {
	Name string
	Dir  bool
	Size int64
	// Mtime is the modification time in Unix seconds, 0 for /dev.
	Mtime int64
}

type handle struct {
	file    *os.File
	writes  bool // opened to write or append
	dir     bool
	entries []Entry
	next    int
	dev     string // a /dev name, or "" for a file
	off     int    // read offset into the staged image or the rtc text
	text    []byte // the rtc text captured at open
}

// ProgramBase is the first address a loaded program may write. Below it
// are the zero page, the stack, and the OS buffers (ADR 0067); the shell
// refuses a load that would change them.
const ProgramBase = 0x0a00

// ShellBase and ShellEnd bound the region the resident shell /bin/sh owns
// (ADR 0110): programs may not write ShellBase through ShellEnd-1. Only the
// boot load of /bin/sh or /bin/sh.asm may.
const (
	ShellBase = 0xbb00
	ShellEnd  = 0xc800
)

// shellMemory reports the first address in [ShellBase, ShellEnd) that the
// bytes [load, load+n) touch.
func shellMemory(load, n int) (int, bool) {
	if n <= 0 || load >= ShellEnd || load+n <= ShellBase {
		return 0, false
	}
	return max(load, ShellBase), true
}

// IsShell reports whether abs names the shell, which may write its region.
func IsShell(abs string) bool { return abs == "/bin/sh" || abs == "/bin/sh.asm" }

// startupSource is the startup screen, which the host builds even in native
// mode so that a boot does not wait for the tools (ADR 0129).
const startupSource = "/bin/splash.asm"

// HasStartupScreen reports whether the root has the startup screen, as an
// image or as its source.
func (f *FS) HasStartupScreen() bool {
	for _, p := range []string{strings.TrimSuffix(startupSource, ".asm"), startupSource} {
		if info, e := f.stat(p); e == OK && info.Mode().IsRegular() {
			return true
		}
	}
	return false
}

// FS is one mounted root and its open handles.
type FS struct {
	root    *os.Root
	hostDir string
	cwd     string
	handles [Handles]*handle
	red     redirect
	// TempDir holds pipe files; empty means the system temporary directory.
	TempDir string
	// Compile turns the C file at a host path into a load image (ADR 0071).
	// Nil refuses .c programs.
	Compile func(hostPath string) ([]byte, error)
	// IncludeDir is the host directory of system includes (include/kernal.asm
	// and the like). An .asm file in the root may .include files inside the
	// root and inside IncludeDir, and nowhere else. Empty allows the root only.
	IncludeDir string
	// Screen draws one character on the screen for /dev/stdout and
	// /dev/stderr (ADR 0077). Nil drops it.
	Screen func(b byte)
	// Key returns the next typed key for /dev/tty. With wait it blocks for
	// one; without, ok is false when none is ready. ok is also false when
	// input has ended. Nil makes reads return 0 bytes.
	Key func(wait bool) (b byte, ok bool)
	// Random returns the next byte of /dev/random, from the kernal RND.
	// Nil makes reads fail with EIO.
	Random func() byte
	// Now is the time source of /dev/rtc; nil uses time.Now.
	Now func() time.Time
	// PutBank writes bytes at an offset of aux bank n for the overlay
	// segments of a program (ADR 0091), and reports false when it cannot.
	// Nil refuses programs that have overlays.
	PutBank func(bank, offset int, b []byte) bool
	// NativeBuild makes Exec hand a .asm or .c file back with EBUILD, so the
	// shell builds it with run, cc and asm instead of the host (ADR 0100).
	// It applies only while the tools are installed in /bin.
	NativeBuild bool
	// NativeLoad makes Exec and Load hand back an image for the shell's 6502
	// loader (EIMAGE) instead of writing memory themselves (ADR 0108). A
	// binary in the root is named by its path; a source the host builds is
	// staged and read as /dev/image.
	NativeLoad bool
	staged     []byte
}

// OverlaySlot is where overlay segment n is kept in aux memory: four 16 KB
// slots in bank 3, then two in bank 2 from $8000 (the compiler's own tables use
// bank 2 below $8000). A segment is at most 16 KB, the overlay window (ADR 0110).
// The runtime in examples/lib/mcc/crt.asm uses the same table.
func OverlaySlot(n int) (bank, offset int, ok bool) {
	switch {
	case n >= 0 && n < 4:
		return 3, n * 0x4000, true
	case n == 4 || n == 5:
		return 2, 0x8000 + (n-4)*0x4000, true
	}
	return 0, 0, false
}

// Open mounts the host directory dir as /.
func Open(dir string) (*FS, error) {
	info, err := os.Stat(dir)
	if err != nil {
		return nil, err
	}
	if !info.IsDir() {
		return nil, fmt.Errorf("not a directory: %s", dir)
	}
	root, err := os.OpenRoot(dir)
	if err != nil {
		return nil, err
	}
	abs, err := filepath.Abs(dir)
	if err != nil {
		return nil, err
	}
	return &FS{root: root, hostDir: abs, cwd: "/"}, nil
}

// Close closes every handle and the root.
func (f *FS) Close() error {
	f.CloseAll()
	return f.root.Close()
}

// Cwd is the absolute current directory.
func (f *FS) Cwd() string { return f.cwd }

// Resolve turns an absolute or cwd-relative path into a clean absolute
// path. ".." at / stays at /.
func (f *FS) Resolve(p string) string {
	if !strings.HasPrefix(p, "/") {
		p = f.cwd + "/" + p
	}
	return path.Clean(p)
}

// rel is the os.Root name for an absolute path.
func rel(abs string) string {
	r := strings.TrimPrefix(abs, "/")
	if r == "" {
		return "."
	}
	return r
}

func errno(err error) Errno {
	switch {
	case err == nil:
		return OK
	case errors.Is(err, fs.ErrNotExist):
		return ENOENT
	case errors.Is(err, fs.ErrExist):
		return EEXIST
	case errors.Is(err, syscall.ENOTDIR):
		return ENOTDIR
	case errors.Is(err, syscall.EISDIR):
		return EISDIR
	case errors.Is(err, fs.ErrPermission):
		return EACCES
	case strings.Contains(err.Error(), "escapes"):
		return EACCES
	}
	return EIO
}

func (f *FS) stat(abs string) (fs.FileInfo, Errno) {
	info, err := f.root.Stat(rel(abs))
	return info, errno(err)
}

// Chdir changes the current directory to a directory inside the root.
func (f *FS) Chdir(p string) Errno {
	abs := f.Resolve(p)
	info, e := f.stat(abs)
	if e != OK {
		return e
	}
	if !info.IsDir() {
		return ENOTDIR
	}
	f.cwd = abs
	return OK
}

// Mkdir creates one directory.
func (f *FS) Mkdir(p string) Errno {
	abs := f.Resolve(p)
	if abs == "/" || abs == devDir {
		return EEXIST
	}
	if isDevPath(abs) {
		return EACCES
	}
	return errno(f.root.Mkdir(rel(abs), 0o755))
}

func (f *FS) slot() (int, Errno) {
	for i, h := range f.handles {
		if h == nil {
			return i, OK
		}
	}
	return 0, EMFILE
}

// OpenFile opens p for reading (a file or a directory listing), writing
// (create or truncate), or appending. It reports the handle and the entry.
func (f *FS) OpenFile(p string, mode int) (int, Entry, Errno) {
	slot, e := f.slot()
	if e != OK {
		return 0, Entry{}, e
	}
	abs := f.Resolve(p)
	name := path.Base(abs)
	if isDevPath(abs) {
		entry, e := f.openDev(slot, abs, mode)
		return slot, entry, e
	}
	if mode == ModeRead {
		info, e := f.stat(abs)
		if e == ENOENT {
			if file, entry, ok := f.systemInclude(abs); ok {
				f.handles[slot] = &handle{file: file}
				return slot, entry, OK
			}
		}
		if e != OK {
			return 0, Entry{}, e
		}
		entry := Entry{Name: name, Dir: info.IsDir(), Size: info.Size()}
		if info.IsDir() {
			entries, e := f.list(abs)
			if e != OK {
				return 0, Entry{}, e
			}
			entry.Size = 0
			f.handles[slot] = &handle{dir: true, entries: entries}
			return slot, entry, OK
		}
		if f.isOutput(info) {
			return 0, Entry{}, EBUSY
		}
		file, err := f.root.Open(rel(abs))
		if err != nil {
			return 0, Entry{}, errno(err)
		}
		f.handles[slot] = &handle{file: file}
		return slot, entry, OK
	}
	flags := os.O_WRONLY | os.O_CREATE | os.O_TRUNC
	switch mode {
	case ModeWrite:
	case ModeAppend:
		flags = os.O_WRONLY | os.O_CREATE | os.O_APPEND
	default:
		return 0, Entry{}, EINVAL
	}
	if info, e := f.stat(abs); e == OK && info.IsDir() {
		return 0, Entry{}, EISDIR
	}
	file, err := f.root.OpenFile(rel(abs), flags, 0o644)
	if err != nil {
		return 0, Entry{}, errno(err)
	}
	info, err := file.Stat()
	if err != nil {
		_ = file.Close()
		return 0, Entry{}, errno(err)
	}
	f.handles[slot] = &handle{file: file, writes: true}
	return slot, Entry{Name: name, Size: info.Size()}, OK
}

func (f *FS) list(abs string) ([]Entry, Errno) {
	dir, err := f.root.Open(rel(abs))
	if err != nil {
		return nil, errno(err)
	}
	defer func() { _ = dir.Close() }()
	infos, err := dir.Readdir(-1)
	if err != nil {
		return nil, errno(err)
	}
	entries := make([]Entry, 0, len(infos))
	for _, info := range infos {
		entry := Entry{Name: info.Name(), Dir: info.IsDir(), Size: info.Size()}
		if info.Mode()&fs.ModeSymlink != 0 {
			if target, e := f.stat(path.Join(abs, info.Name())); e == OK {
				entry.Dir, entry.Size = target.IsDir(), target.Size()
			}
		}
		if entry.Dir {
			entry.Size = 0
		}
		entries = append(entries, entry)
	}
	sort.Slice(entries, func(i, j int) bool { return entries[i].Name < entries[j].Name })
	return entries, OK
}

func (f *FS) get(h int) (*handle, Errno) {
	if h < 0 || h >= Handles || f.handles[h] == nil {
		return nil, EBADF
	}
	return f.handles[h], OK
}

// Read fills buf (at most BlockSize bytes) from h; 0 means end of file.
func (f *FS) Read(h int, buf []byte) (int, Errno) {
	hd, e := f.get(h)
	if e != OK {
		return 0, e
	}
	if hd.dir {
		return 0, EISDIR
	}
	if len(buf) > BlockSize {
		buf = buf[:BlockSize]
	}
	if hd.dev == imageDev {
		n := copy(buf, f.staged[min(hd.off, len(f.staged)):])
		hd.off += n
		return n, OK
	}
	if hd.dev != "" {
		return f.readDev(hd, buf)
	}
	n, err := io.ReadFull(hd.file, buf)
	if err == io.EOF || err == io.ErrUnexpectedEOF {
		err = nil
	}
	return n, errno(err)
}

// Seek sets the position of the next read from h, counted from the start of
// the file. A position past the end is allowed, and a read there gives 0 bytes.
func (f *FS) Seek(h int, at int64) Errno {
	hd, e := f.get(h)
	switch {
	case e != OK:
		return e
	case hd.dir:
		return EISDIR
	case hd.dev == imageDev:
		hd.off = int(at)
		return OK
	case hd.dev != "":
		return ESPIPE
	case hd.writes:
		return EBADF
	}
	_, err := hd.file.Seek(at, io.SeekStart)
	return errno(err)
}

// Write writes data to h.
func (f *FS) Write(h int, data []byte) Errno {
	hd, e := f.get(h)
	if e != OK {
		return e
	}
	if hd.dir {
		return EISDIR
	}
	if hd.dev != "" {
		f.writeDev(hd.dev, data)
		return OK
	}
	_, err := hd.file.Write(data)
	return errno(err)
}

// ReadDir returns the next entry of the listing h; ok is false at the end.
func (f *FS) ReadDir(h int) (Entry, bool, Errno) {
	hd, e := f.get(h)
	if e != OK {
		return Entry{}, false, e
	}
	if !hd.dir {
		return Entry{}, false, ENOTDIR
	}
	if hd.next >= len(hd.entries) {
		return Entry{}, false, OK
	}
	entry := hd.entries[hd.next]
	hd.next++
	return entry, true, OK
}

// CloseHandle releases h; CloseAll releases every handle.
func (f *FS) CloseHandle(h int) Errno {
	hd, e := f.get(h)
	if e != OK {
		return e
	}
	f.handles[h] = nil
	if hd.file != nil {
		return errno(hd.file.Close())
	}
	return OK
}

// Take hands the file open for reading at h to the caller, who closes it, and
// frees the handle. left is how many bytes are after its position.
func (f *FS) Take(h int) (file *os.File, left int64, e Errno) {
	hd, e := f.get(h)
	if e != OK {
		return nil, 0, e
	}
	if hd.dir {
		return nil, 0, EISDIR
	}
	if hd.file == nil || hd.writes {
		return nil, 0, EBADF
	}
	info, err := hd.file.Stat()
	if err != nil {
		return nil, 0, errno(err)
	}
	at, err := hd.file.Seek(0, io.SeekCurrent)
	if err != nil {
		return nil, 0, errno(err)
	}
	f.handles[h] = nil
	return hd.file, max(info.Size()-at, 0), OK
}

// It also ends redirection and deletes every pipe file.
func (f *FS) CloseAll() {
	f.closeHandles()
	f.endRedirects()
}

func (f *FS) closeHandles() {
	for i := range f.handles {
		if f.handles[i] != nil {
			_ = f.CloseHandle(i)
		}
	}
}

// Message is the Linux-style text for e.
func (e Errno) Message() string {
	switch e {
	case ENOENT:
		return "No such file or directory"
	case ENOTDIR:
		return "Not a directory"
	case EISDIR:
		return "Is a directory"
	case EACCES:
		return "Permission denied"
	case EMFILE:
		return "Too many open files"
	}
	return "I/O error"
}

// Exec loads a program into memory and returns its entry. A name without
// "/" is looked up in /bin: /bin/name (a binary whose first two bytes are
// its load address, or source when name ends in .asm or .c), else
// /bin/name.asm assembled at its origin, else /bin/name.c compiled, and
// ENOENT with no message when none exists. A name with "/" is a path
// resolved from the current directory: a .asm file is assembled, a .c file
// compiled, anything else loads as a binary, and errors carry their
// message. Programs that would write $D000-$FFFF are refused and memory is
// left unchanged.
func (f *FS) Exec(c *cpu.CPU, name string) (uint16, Errno, string) {
	if name == "" {
		return 0, ENOENT, ""
	}
	if src, ok := f.nativeSource(name); ok {
		return 0, EBUILD, src
	}
	if strings.Contains(name, "/") {
		return f.execPath(c, name)
	}
	bin := "/bin/" + name
	for _, p := range []string{bin, bin + ".asm", bin + ".c"} {
		if info, e := f.stat(p); e == OK && info.Mode().IsRegular() {
			return f.loadFile(c, p)
		}
	}
	return 0, ENOENT, ""
}

// nativeSource reports the root path of the source file name resolves to when
// native build mode is on and the tools that build it are in /bin. The startup
// screen is left to the host.
func (f *FS) nativeSource(name string) (string, bool) {
	if !f.NativeBuild {
		return "", false
	}
	var abs string
	if strings.Contains(name, "/") {
		abs = f.Resolve(name)
		if info, e := f.stat(abs); e != OK || !info.Mode().IsRegular() {
			return "", false
		}
	} else {
		bin := "/bin/" + name
		for _, p := range []string{bin, bin + ".asm", bin + ".c"} {
			if info, e := f.stat(p); e == OK && info.Mode().IsRegular() {
				abs = p
				break
			}
		}
	}
	if abs == startupSource {
		return "", false
	}
	tools := []string{"run", "cc", "asm"}
	switch path.Ext(abs) {
	case ".asm":
	case ".c":
		tools = append(tools, "cpp", "mcc")
	default:
		return "", false
	}
	for _, t := range tools {
		if !f.loadable("/bin/" + t) {
			return "", false
		}
	}
	return abs, true
}

// loadable reports whether the file at abs is a load image that Exec would
// accept: an address and at least one byte, none below ProgramBase or in
// firmware. A tool built too large for memory does not count as installed.
func (f *FS) loadable(abs string) bool {
	body, err := f.root.ReadFile(rel(abs))
	if err != nil || len(body) < 3 {
		return false
	}
	load := uint16(body[0]) | uint16(body[1])<<8
	if load < ProgramBase {
		return false
	}
	if _, bad := shellMemory(int(load), len(body)-2); bad {
		return false
	}
	_, bad := computer.FirstFirmware(load, len(body)-2)
	return !bad
}

// Load loads the file at path p without looking in /bin: a .asm file is
// assembled at its origin and anything else loads as a binary. Every
// error carries its message.
func (f *FS) Load(c *cpu.CPU, p string) (uint16, Errno, string) {
	if p == "" {
		return 0, ENOENT, ENOENT.Message()
	}
	return f.execPath(c, p)
}

func (f *FS) execPath(c *cpu.CPU, p string) (uint16, Errno, string) {
	abs := f.Resolve(p)
	info, e := f.stat(abs)
	if e != OK {
		return 0, e, e.Message()
	}
	if info.IsDir() {
		return 0, EISDIR, EISDIR.Message()
	}
	return f.loadFile(c, abs)
}

// loadFile assembles, compiles, or loads the file at abs by its extension.
func (f *FS) loadFile(c *cpu.CPU, abs string) (uint16, Errno, string) {
	if f.NativeLoad {
		return f.stageFile(c, abs)
	}
	switch path.Ext(abs) {
	case ".asm":
		return f.assembleFile(c, abs)
	case ".c":
		return f.compileFile(c, abs)
	}
	return f.loadBinary(c, abs)
}

// compileFile compiles the C source at abs on the host, then loads the
// image as a binary.
func (f *FS) compileFile(c *cpu.CPU, abs string) (uint16, Errno, string) {
	if f.Compile == nil {
		return 0, ENOEXEC, "no C compiler"
	}
	body, err := f.Compile(filepath.Join(f.hostDir, filepath.FromSlash(rel(abs))))
	if err != nil {
		return 0, ENOEXEC, err.Error()
	}
	return f.loadImage(c, body)
}

// assembleFile assembles the source at abs with .include resolved from its
// host directory.
func (f *FS) assembleFile(c *cpu.CPU, abs string) (uint16, Errno, string) {
	saved := c.Memory
	origin, segs, e, msg := f.assembleInto(c, abs)
	if e != OK {
		return 0, e, msg
	}
	if msg := f.putSegments(segs); msg != "" {
		c.Memory = saved
		return 0, ENOEXEC, msg
	}
	return origin, OK, ""
}

// assembleInto assembles the source at abs into c and refuses a program that
// writes firmware or OS memory. A failure leaves c unchanged.
func (f *FS) assembleInto(c *cpu.CPU, abs string) (uint16, []assemble.Segment, Errno, string) {
	body, err := f.root.ReadFile(rel(abs))
	if err != nil {
		return 0, nil, errno(err), err.Error()
	}
	saved := c.Memory
	dir := filepath.Join(f.hostDir, filepath.FromSlash(path.Dir(abs)))
	origin, segs, err := assemble.AssembleOverlays(c, string(body), dir, f.hostDir, f.includeAllowed)
	if err != nil {
		c.Memory = saved
		return 0, nil, ENOEXEC, err.Error()
	}
	if addr, bad := computer.FirstFirmwareChange(&saved, &c.Memory); bad {
		c.Memory = saved
		return 0, nil, ENOEXEC, fmt.Sprintf("writes firmware at $%04X", addr)
	}
	for addr := 0; addr < ProgramBase; addr++ {
		if saved[addr] != c.Memory[addr] {
			c.Memory = saved
			return 0, nil, ENOEXEC, fmt.Sprintf("writes OS memory at $%04X", addr)
		}
	}
	if !IsShell(abs) {
		for addr := ShellBase; addr < ShellEnd; addr++ {
			if saved[addr] != c.Memory[addr] {
				c.Memory = saved
				return 0, nil, ENOEXEC, fmt.Sprintf("writes shell memory at $%04X", addr)
			}
		}
	}
	return origin, segs, OK, ""
}

// putSegments keeps the overlay segments of a program in aux memory. It checks
// every slot before it writes any, and returns an error text, or "".
func (f *FS) putSegments(segs []assemble.Segment) string {
	if len(segs) == 0 {
		return ""
	}
	if f.PutBank == nil {
		return "no overlay store"
	}
	for _, seg := range segs {
		if _, _, ok := OverlaySlot(seg.N); !ok {
			return fmt.Sprintf("overlay %d has no slot in the store", seg.N)
		}
	}
	for _, seg := range segs {
		bank, offset, _ := OverlaySlot(seg.N)
		if !f.PutBank(bank, offset, seg.Bytes) {
			return fmt.Sprintf("cannot write overlay %d to aux bank %d", seg.N, bank)
		}
	}
	return ""
}

// systemInclude opens a file of IncludeDir for reading when abs is a path
// under /include that the root does not have, so a program in the root finds
// include/kernal.asm as /include/kernal.asm, which is where ../include/ from
// the root or from /bin lands (ADR 0096). The root's own files win.
func (f *FS) systemInclude(abs string) (*os.File, Entry, bool) {
	name, ok := strings.CutPrefix(abs, "/include/")
	if !ok || f.IncludeDir == "" || name == "" {
		return nil, Entry{}, false
	}
	dir, err := os.OpenRoot(f.IncludeDir)
	if err != nil {
		return nil, Entry{}, false
	}
	defer func() { _ = dir.Close() }()
	file, err := dir.Open(name)
	if err != nil {
		return nil, Entry{}, false
	}
	info, err := file.Stat()
	if err != nil || !info.Mode().IsRegular() {
		_ = file.Close()
		return nil, Entry{}, false
	}
	return file, Entry{Name: path.Base(abs), Size: info.Size(), Mtime: info.ModTime().Unix()}, true
}

// includeAllowed reports whether the host file at abs, after symlinks, lies
// inside the mounted root or the system include directory.
func (f *FS) includeAllowed(abs string) bool {
	real, err := filepath.EvalSymlinks(abs)
	if err != nil {
		return true // unreadable: the include fails on its own with "cannot include"
	}
	for _, dir := range []string{f.hostDir, f.IncludeDir} {
		if dir == "" {
			continue
		}
		base, err := filepath.EvalSymlinks(dir)
		if err != nil {
			continue
		}
		if r, err := filepath.Rel(base, real); err == nil && r != ".." && !strings.HasPrefix(r, ".."+string(filepath.Separator)) {
			return true
		}
	}
	return false
}

func (f *FS) loadBinary(c *cpu.CPU, bin string) (uint16, Errno, string) {
	body, err := f.root.ReadFile(rel(bin))
	if err != nil {
		return 0, errno(err), err.Error()
	}
	return f.loadImage(c, body)
}

// loadImage loads a load image: two bytes of address, then the bytes.
func (f *FS) loadImage(c *cpu.CPU, body []byte) (uint16, Errno, string) {
	if len(body) < 3 {
		return 0, ENOEXEC, "not an executable"
	}
	load := uint16(body[0]) | uint16(body[1])<<8
	image := body[2:]
	if addr, bad := computer.FirstFirmware(load, len(image)); bad {
		return 0, ENOEXEC, fmt.Sprintf("writes firmware at $%04X", addr)
	}
	for i := range image {
		if addr := load + uint16(i); addr < ProgramBase {
			return 0, ENOEXEC, fmt.Sprintf("writes OS memory at $%04X", addr)
		}
	}
	if addr, bad := shellMemory(int(load), len(image)); bad {
		return 0, ENOEXEC, fmt.Sprintf("writes shell memory at $%04X", addr)
	}
	for i, b := range image {
		c.Memory[load+uint16(i)] = b
	}
	return load, OK, ""
}
