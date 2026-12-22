package osfs

import (
	"path"
	"strings"
)

// The virtual /dev holds the standard streams (ADR 0077). It is served
// before the mounted root, so a host directory named dev is shadowed.

const devDir = "/dev"

// devNames lists the devices in /dev, in the order readdir returns them.
var devNames = []string{"stdin", "stdout", "stderr"}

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
	case mode == ModeRead && name != "stdin":
		return Entry{}, EACCES
	case mode != ModeRead && mode != ModeWrite && mode != ModeAppend:
		return Entry{}, EINVAL
	case mode != ModeRead && name == "stdin":
		return Entry{}, EACCES
	}
	f.handles[slot] = &handle{dev: name}
	return Entry{Name: name}, OK
}

// readDev reads standard input: the redirect file or pipe, LF as Return,
// and 0 bytes at its end or when input is not redirected.
func (f *FS) readDev(buf []byte) int {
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

// writeDev writes to stdout or stderr. stdout follows a redirect; stderr
// and an unredirected stdout draw on the screen through Screen.
func (f *FS) writeDev(name string, data []byte) {
	for _, b := range data {
		if name == "stdout" && f.red.out != nil {
			f.Put(b)
		} else if f.Screen != nil {
			f.Screen(b)
		}
	}
}

// devRedirect handles a redirect to or from a /dev name: the stream itself
// is accepted and changes nothing, anything else is refused.
func devRedirect(abs, want string) Errno {
	name := device(abs)
	switch {
	case name == want || want == "stdout" && name == "stderr":
		return OK
	case isDevPath(abs) && name == "":
		return ENOENT
	}
	return EACCES
}
