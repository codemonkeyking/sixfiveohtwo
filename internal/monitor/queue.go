package monitor

import "github.com/codemonkeyking/sixfiveohtwo/internal/osfs"

// The shell runs the lines a program queued once it returns (ADR 0095).
const (
	maxQueued    = 16
	maxQueuedLen = 79
)

// serviceQueue handles SYSQUEUE: append the line at PATHPTR to the queue.
// It fails with EFBIG when the queue is full or the line is too long, and
// leaves the queue unchanged.
func (h *Host) serviceQueue() osfs.Errno {
	if h.fs == nil {
		return osfs.ENOSYS
	}
	line := cString(h.CPU, wordAt(h.CPU, osPath))
	if len(line) > maxQueuedLen || len(h.queue) >= maxQueued {
		return osfs.EFBIG
	}
	h.queue = append(h.queue, line)
	return osfs.OK
}

// nextQueued hands the oldest queued line to the shell as if it were typed:
// LINE and COUNT hold it, and DFLAG is nonzero so the shell echoes it and
// checks it for < > and | itself, as for a typed line.
func (h *Host) nextQueued() osfs.Errno {
	if len(h.queue) == 0 {
		return osfs.OK
	}
	line := h.queue[0]
	h.queue = h.queue[1:]
	putString(h.CPU, osLine, line)
	setCount(h.CPU, len(line))
	h.CPU.Memory[osDFlag] = 0x80
	return osfs.OK
}
