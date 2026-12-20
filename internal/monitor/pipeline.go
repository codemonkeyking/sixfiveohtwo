package monitor

import (
	"strings"

	"github.com/codemonkeyking/sixfiveohtwo/internal/osfs"
)

// osLine is the shell's typed-line buffer (rom/shell.asm LINE).
const osLine = 0x0200

// stage is one command of a pipeline with its own < and > paths.
type stage struct {
	words   []string
	in, out string
}

// pipeline is the line being run, kept on the host so a program in one
// stage cannot overwrite the stages after it (ADR 0068).
type pipeline struct {
	stages []stage
	at     int
}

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

// parseLine splits a typed line into stages at | and pulls out < and >
// with their paths. It returns nil stages and no message when the line
// has no operator, and a message for a bad line.
func parseLine(line string) ([]stage, string) {
	words := strings.Fields(line)
	ops := false
	for _, w := range words {
		if w == "|" || w == "<" || w == ">" {
			ops = true
		}
	}
	if !ops {
		return nil, ""
	}
	var stages []stage
	cur := stage{}
	for i := 0; i < len(words); i++ {
		switch w := words[i]; w {
		case "|":
			if len(cur.words) == 0 {
				return nil, "missing command near |"
			}
			stages = append(stages, cur)
			cur = stage{}
		case "<", ">":
			if i+1 >= len(words) || isOp(words[i+1]) {
				return nil, "missing file after " + w
			}
			i++
			dst := &cur.out
			if w == "<" {
				dst = &cur.in
			}
			if *dst != "" {
				return nil, "too many redirects"
			}
			*dst = words[i]
		default:
			cur.words = append(cur.words, w)
		}
	}
	if len(cur.words) == 0 {
		if len(stages) > 0 {
			return nil, "missing command near |"
		}
		return nil, "missing command"
	}
	stages = append(stages, cur)
	last := len(stages) - 1
	for i, s := range stages {
		if s.in != "" && i > 0 || s.out != "" && i < last {
			return nil, "misplaced redirect"
		}
	}
	return stages, ""
}

func isOp(w string) bool { return w == "|" || w == "<" || w == ">" }

// serviceLine handles request 27: check the line at LINE, open the first
// stage, and leave its command in LINE with its length in COUNT.
func (h *Host) serviceLine() osfs.Errno {
	c := h.CPU
	line := cString(c, osLine)
	setCount(c, len(line))
	stages, msg := parseLine(line)
	if msg == "" && stages != nil && h.fs == nil {
		msg = "redirection needs a mounted root"
	}
	if msg != "" {
		putString(c, osIOBuf, msg)
		return osfs.EINVAL
	}
	if stages == nil {
		return osfs.OK
	}
	h.pipe = &pipeline{stages: stages}
	return h.startStage()
}

// startStage opens the current stage's files and writes its command.
func (h *Host) startStage() osfs.Errno {
	p := h.pipe
	s := p.stages[p.at]
	last := p.at == len(p.stages)-1
	e, path := osfs.OK, ""
	switch {
	case p.at > 0:
		e, path = h.fs.PipeIn(), "pipe"
	case s.in != "":
		e, path = h.fs.RedirectIn(s.in), s.in
	}
	if e == osfs.OK {
		switch {
		case !last:
			e, path = h.fs.PipeOut(), "pipe"
		case s.out != "":
			e, path = h.fs.RedirectOut(s.out), s.out
		}
	}
	if e != osfs.OK {
		h.dropPipe()
		putString(h.CPU, osIOBuf, path+": "+errString(e))
		return e
	}
	cmd := strings.Join(s.words, " ")
	if len(cmd) > 254 {
		cmd = cmd[:254]
	}
	putString(h.CPU, osLine, cmd)
	setCount(h.CPU, len(cmd))
	return osfs.OK
}

// serviceStageDone handles request 28: end the stage, then set up the
// next one or leave COUNT 0.
func (h *Host) serviceStageDone() osfs.Errno {
	c := h.CPU
	setCount(c, 0)
	c.Memory[osDFlag] = 0
	h.endProgram()
	if status := c.Memory[osExit]; status != 0 {
		h.queue = nil
		c.Memory[osExit] = 0
	}
	if h.pipe == nil {
		return h.nextQueued()
	}
	h.fs.StageDone()
	h.clearHold()
	h.pipe.at++
	if h.pipe.at >= len(h.pipe.stages) {
		h.pipe = nil
		return h.nextQueued()
	}
	return h.startStage()
}

// dropPipe ends the pipeline and every redirect, so a message reaches the
// screen and no later stage runs.
func (h *Host) dropPipe() {
	if h.pipe == nil {
		return
	}
	h.pipe = nil
	h.fs.CloseAll()
	h.clearHold()
}
