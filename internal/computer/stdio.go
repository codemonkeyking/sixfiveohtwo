package computer

// The standard-I/O port (ADR 0068) lets the OS redirect kernal character
// output and key input to host files. CHROUT, COUT, and RDKEY test
// StdStat with BIT: bit 7 means output goes to StdPut, bit 6 means input
// comes from StdGet. Bit 0 is the hold bit, which a program sets to reach
// the real screen and keyboard while a redirect is on.
const (
	StdStat = 0x08a0 // read: status; store: bit 0 sets hold
	StdPut  = 0x08a1 // store: append a byte to the output file
	StdGet  = 0x08a2 // read: next byte of the input file
	StdLast = StdGet

	StdOut  = 0x80 // output is redirected and hold is off
	StdIn   = 0x40 // input is redirected and hold is off
	StdHold = 0x01
)

// StdIO is the host side of the port, served by the mounted root.
type StdIO interface {
	// Redirects reports whether output and input are redirected.
	Redirects() (out, in bool)
	// Put appends one output byte; the host turns Return into LF.
	Put(b byte)
	// Get returns the next input byte, LF as Return and $04 at the end.
	Get() byte
}

// SetStdIO wires the port to s, or unwires it when s is nil. Hold is cleared.
func (m *Computer) SetStdIO(s StdIO) {
	m.stdio = s
	m.hold = false
}

// ClearHold turns the hold bit off, as the OS does before each prompt.
func (m *Computer) ClearHold() { m.hold = false }

// SetHold turns the hold bit on or off, as a store to $08A0 does.
func (m *Computer) SetHold(on bool) {
	if m.stdio != nil {
		m.hold = on
	}
}

// StdStatus reads $08A0 without side effects.
func (m *Computer) StdStatus() byte { return m.stdStatus() }

func (m *Computer) stdStatus() byte {
	if m.stdio == nil {
		return 0
	}
	out, in := m.stdio.Redirects()
	var v byte
	if m.hold {
		v |= StdHold
	} else {
		if out {
			v |= StdOut
		}
		if in {
			v |= StdIn
		}
	}
	return v
}

func (m *Computer) stdLoad(addr uint16) (byte, bool) {
	switch addr {
	case StdStat:
		return m.stdStatus(), true
	case StdGet:
		if m.stdio == nil {
			return 0, true
		}
		return m.stdio.Get(), true
	case StdPut:
		return 0, true
	}
	return 0, false
}

func (m *Computer) stdStore(addr uint16, value byte) bool {
	switch addr {
	case StdStat:
		if m.stdio != nil {
			m.hold = value&StdHold != 0
		}
		return true
	case StdPut:
		if m.stdio != nil {
			m.stdio.Put(value)
		}
		return true
	case StdGet:
		return true
	}
	return false
}
