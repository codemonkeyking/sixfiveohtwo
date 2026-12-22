package osfs

import (
	"path"
	"strings"
	"time"
)

// The virtual /dev holds the standard streams (ADR 0077). It is served
// before the mounted root, so a host directory named dev is shadowed.

const devDir = "/dev"

// devNames lists the devices in /dev, in the order readdir returns them.
var devNames = []string{"stdin", "stdout", "stderr", "null", "zero", "tty", "rtc", "random"}

// isDevPath reports whether abs is /dev or below it.
func isDevPath(abs string) bool {
	return abs == devDir || strings.HasPrefix(abs, devDir+"/")
}

// imageDev is the hidden /dev/image: the image the host last staged for the
// shell's loader (ADR 0108). It is read-only and not listed.
const imageDev = "image"

// device returns the device name for abs, or "" when abs is not a device.
func device(abs string) string {
	if path.Dir(abs) != devDir {
		return ""
	}
	name := path.Base(abs)
	if name == imageDev {
		return name
	}
	for _, n := range devNames {
		if n == name {
			return n
		}
	}
	return ""
}

// openDev opens a path at or below /dev into slot.
func (f *FS) openDev(slot int, abs string, mode int) (Entry, Errno) {
	if abs == devDir {
		if mode != ModeRead {
			return Entry{}, EISDIR
		}
		entries := make([]Entry, len(devNames))
		for i, n := range devNames {
			entries[i] = Entry{Name: n}
		}
		f.handles[slot] = &handle{dir: true, entries: entries}
		return Entry{Name: "dev", Dir: true}, OK
	}
	name := device(abs)
	switch {
	case name == "" && mode == ModeRead:
		return Entry{}, ENOENT
	case name == "":
		return Entry{}, EACCES
	case name == imageDev && mode == ModeRead:
		f.handles[slot] = &handle{dev: name}
		return Entry{Name: name, Size: int64(len(f.staged))}, OK
	case name == imageDev:
		return Entry{}, EACCES
	case mode != ModeRead && mode != ModeWrite && mode != ModeAppend:
		return Entry{}, EINVAL
	case mode == ModeRead && !readableDev[name]:
		return Entry{}, EACCES
	case mode != ModeRead && !writableDev[name]:
		return Entry{}, EACCES
	}
	hd := &handle{dev: name}
	if name == "rtc" {
		now := time.Now
		if f.Now != nil {
			now = f.Now
		}
		hd.text = []byte(now().Format("2006-01-02 15:04:05") + "\n")
	}
	f.handles[slot] = hd
	return Entry{Name: name}, OK
}

// readableDev and writableDev give the open modes each device allows.
var readableDev = map[string]bool{"stdin": true, "null": true, "zero": true, "tty": true, "rtc": true, "random": true}
var writableDev = map[string]bool{"stdout": true, "stderr": true, "null": true, "zero": true, "tty": true}

// readDev reads from a device. stdin is the redirect file or pipe, LF as
// Return, with 0 bytes at its end or when input is not redirected.
func (f *FS) readDev(hd *handle, buf []byte) (int, Errno) {
	switch hd.dev {
	case "zero":
		clear(buf)
		return len(buf), OK
	case "rtc":
		n := copy(buf, hd.text[min(hd.off, len(hd.text)):])
		hd.off += n
		return n, OK
	case "random":
		if f.Random == nil {
			return 0, EIO
		}
		for i := range buf {
			buf[i] = f.Random()
		}
		return len(buf), OK
	case "stdin":
		return f.readStdin(buf), OK
	case "tty":
		return f.readTty(buf), OK
	}
	return 0, OK
}

// readTty waits for one typed key, then takes the keys already ready until
// buf is full. It returns 0 bytes without a keyboard or when input ended.
func (f *FS) readTty(buf []byte) int {
	n := 0
	for f.Key != nil && n < len(buf) {
		b, ok := f.Key(n == 0)
		if !ok {
			break
		}
		buf[n] = b
		n++
	}
	return n
}

// readStdin reads the redirect file or pipe, LF as Return.
func (f *FS) readStdin(buf []byte) int {
	n := 0
	for f.red.in != nil && n < len(buf) {
		b, err := f.red.in.ReadByte()
		if err != nil {
			break
		}
		if b == lf {
			b = cr
		}
		buf[n] = b
		n++
	}
	return n
}

// writeDev writes to a device. stdout follows a redirect; stderr, tty and an
// unredirected stdout draw on the screen through Screen; null and zero
// discard.
func (f *FS) writeDev(name string, data []byte) {
	if name == "null" || name == "zero" {
		return
	}
	for _, b := range data {
		if name == "stdout" && f.red.out != nil {
			f.Put(b)
		} else if f.Screen != nil {
			f.Screen(b)
		}
	}
}

// devRedirect handles a redirect to or from a /dev name: the stream itself
// is accepted and changes nothing, null discards, anything else is refused.
func devRedirect(abs, want string) Errno {
	name := device(abs)
	switch {
	case name == "null":
		return OK
	case name == want || want == "stdout" && name == "stderr":
		return OK
	case isDevPath(abs) && name == "":
		return ENOENT
	}
	return EACCES
}
