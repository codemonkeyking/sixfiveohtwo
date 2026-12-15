package computer

import "time"

// The real-time clock (ADR 0075) gives programs the host's local date and
// time. A store to RTCSnap captures the time once; loads of the other
// registers return that capture, so the fields always agree. All fields are
// binary. Before the first capture every register reads $00.
const (
	RTCSnap  = 0xd0b0 // store: capture; load: $00
	RTCYearL = 0xd0b1
	RTCYearH = 0xd0b2
	RTCMonth = 0xd0b3 // 1-12
	RTCDay   = 0xd0b4 // 1-31
	RTCHour  = 0xd0b5 // 0-23
	RTCMin   = 0xd0b6 // 0-59
	RTCSec   = 0xd0b7 // 0-59
	RTCLast  = RTCSec
)

// SetNow sets the host time source, or restores time.Now when f is nil.
func (m *Computer) SetNow(f func() time.Time) { m.now = f }

func (m *Computer) rtcSnapshot() {
	now := time.Now
	if m.now != nil {
		now = m.now
	}
	t := now()
	m.rtc = [RTCLast - RTCSnap + 1]byte{
		0,
		byte(t.Year()), byte(t.Year() >> 8),
		byte(t.Month()), byte(t.Day()),
		byte(t.Hour()), byte(t.Minute()), byte(t.Second()),
	}
}

func (m *Computer) rtcLoad(addr uint16) (byte, bool) {
	if addr < RTCSnap || addr > RTCLast {
		return 0, false
	}
	return m.rtc[addr-RTCSnap], true
}

func (m *Computer) rtcStore(addr uint16) bool {
	if addr == RTCSnap {
		m.rtcSnapshot()
		return true
	}
	return addr > RTCSnap && addr <= RTCLast
}
