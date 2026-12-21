package monitor

import (
	"github.com/codemonkeyking/sixfiveohtwo/internal/osfs"
)

// osLine is the shell's typed-line buffer (rom/shell.asm LINE).
const osLine = 0x0200

// Stage open flags in OMODE for request 27.
const (
	stagePipeIn  = 1 // input comes from the previous stage's pipe file
	stagePipeOut = 2 // output goes to a new pipe file
	stageIn      = 4 // input comes from the file at PATHPTR
	stageOut     = 8 // output goes to the file at COUNT (a pointer)
)

var errText = map[osfs.Errno]string{
	osfs.ENOENT:  "No such file or directory",
	osfs.EACCES:  "Permission denied",
	osfs.EEXIST:  "File exists",
	osfs.ENOTDIR: "Not a directory",
	osfs.EISDIR:  "Is a directory",
	osfs.EMFILE:  "Too many open files",
}

func errString(e osfs.Errno) string {
	if s, ok := errText[e]; ok {
		return s
	}
	return "I/O error"
}

// serviceRedirect handles request 27: open the redirects and pipe ends of
// the stage the shell is about to run (the shell parses the line, ADR 0101).
func (h *Host) serviceRedirect() osfs.Errno {
	c := h.CPU
	mode := c.Memory[osMode]
	if h.fs == nil {
		putString(c, osIOBuf, "redirection needs a mounted root")
		return osfs.EINVAL
	}
	e, path := osfs.OK, ""
	switch {
	case mode&stagePipeIn != 0:
		e, path = h.fs.PipeIn(), "pipe"
	case mode&stageIn != 0:
		path = cString(c, wordAt(c, osPath))
		e = h.fs.RedirectIn(path)
	}
	if e == osfs.OK {
		switch {
		case mode&stagePipeOut != 0:
			e, path = h.fs.PipeOut(), "pipe"
		case mode&stageOut != 0:
			path = cString(c, wordAt(c, osCount))
			e = h.fs.RedirectOut(path)
		}
	}
	if e != osfs.OK {
		h.dropRedirects()
		putString(c, osIOBuf, path+": "+errString(e))
		return e
	}
	return osfs.OK
}

// serviceStageDone handles request 28: end the program, then either close
// the stage's redirects (OMODE nonzero, the shell is mid-pipeline) or hand
// back the next queued line.
func (h *Host) serviceStageDone() osfs.Errno {
	c := h.CPU
	inPipe := c.Memory[osMode] != 0
	setCount(c, 0)
	c.Memory[osDFlag] = 0
	h.endProgram()
	if status := c.Memory[osExit]; status != 0 {
		h.queue = nil
		c.Memory[osExit] = 0
	}
	if !inPipe {
		return h.nextQueued()
	}
	h.fs.StageDone()
	h.clearHold()
	return osfs.OK
}

// dropRedirects closes every redirect and pipe file, so a message reaches
// the screen.
func (h *Host) dropRedirects() {
	if h.fs == nil {
		return
	}
	h.fs.CloseAll()
	h.clearHold()
}
