package monitor

const ctrlC = 0x03

// RunHooks lets the launcher pace a shell program and stop it. Start is
// called when the program starts and again after each key wait, Sync after
// each slice, Break before each slice (true stops the program), and Done
// when the program has ended.
type RunHooks interface {
	Start(cycles uint64)
	Sync(cycles uint64)
	Break() bool
	Done()
}

// KeyPoll reads a key without waiting: ready is false when none is
// pending, and halt is true when the source closed or the key is Ctrl+C.
type KeyPoll func() (b byte, ready bool, halt bool)

// WithTryKey lets a shell program take a pending key at each BRK.
func WithTryKey(poll KeyPoll) Option {
	return func(h *Host) { h.tryKey = poll }
}

// WithTyped types keys into the session before any of its own, such as a line
// for the shell to run first.
func WithTyped(keys string) Option {
	return func(h *Host) { h.keys = append(h.keys, TranslateKeys([]byte(keys))...) }
}

// WithTitle reports the name of each program the shell loads or runs:
// its base name without the extension. The window uses it as its title.
func WithTitle(title func(name string)) Option {
	return func(h *Host) { h.title = title }
}

// Option configures a Host.
type Option func(*Host)

// WithBanks gives the host the computer's aux banks (bank 1 is the text
// bank), for terminal paints and n/ monitor lines.
func WithBanks(bank func(n int) *[65536]byte) Option {
	return func(h *Host) { h.bank = bank }
}

// textBank is the text bank, or a scratch bank when none was given.
func (h *Host) textBank() *[65536]byte {
	if h.bank != nil {
		if b := h.bank(1); b != nil {
			return b
		}
	}
	if h.scratch == nil {
		h.scratch = new([65536]byte)
	}
	return h.scratch
}

// WithRunHooks paces and breaks shell programs through hooks.
func WithRunHooks(hooks RunHooks) Option {
	return func(h *Host) { h.hooks = hooks }
}

// WithTimerReset lets the host stop the interval timer when a program or a
// GO ends, so no interrupt reaches memory it left (ADR 0113).
func WithTimerReset(reset func()) Option {
	return func(h *Host) { h.resetTimer = reset }
}

// WithSoundAdvance is told the cycle count at each slice of a run, so sound
// keeps coming from a program that never stops. It does not pace.
func WithSoundAdvance(advance func(cycles uint64)) Option {
	return func(h *Host) { h.advanceSound = advance }
}

// WithFrame is told the cycle count each time a screen is ready to be seen:
// at a program's BRK, a timer halt, and a key wait.
func WithFrame(frame func(cycles uint64)) Option {
	return func(h *Host) { h.frame = frame }
}

func (h *Host) reportFrame() {
	if h.frame != nil {
		h.frame(h.CPU.Cycles)
	}
}

// limitSlice is how often, in instructions, a session with a cycle limit
// checks it.
const limitSlice = 10000

// WithCycleLimit ends the session at the first stop at or after limit cycles
// from now. Until then the end of piped input does not stop a program.
func WithCycleLimit(limit uint64) Option {
	return func(h *Host) { h.limit, h.counted = limit, h.CPU.Cycles }
}

// countCycles adds the cycles since the last call. A GO puts the count back,
// which adds nothing.
func (h *Host) countCycles() {
	if now := h.CPU.Cycles; now > h.counted {
		h.elapsed += now - h.counted
	}
	h.counted = h.CPU.Cycles
}

func (h *Host) overLimit() bool { return h.limit != 0 && h.elapsed >= h.limit }

func (h *Host) stopTimer() {
	if h.resetTimer != nil {
		h.resetTimer()
	}
}

// showFrame paces the clock and repaints the screen at a BRK or a halt.
func (h *Host) showFrame() {
	c := h.CPU
	if h.hooks != nil {
		h.hooks.Sync(c.Cycles)
	}
	if (h.full || h.always) && h.Screen != nil {
		h.Screen.Paint(c)
	}
	h.reportFrame()
}

// halted shows a frame at a timer halt. It takes no key; only an interrupt
// stops the program.
func (h *Host) halted() {
	h.showFrame()
	if h.prog != "" && h.hooks != nil && h.hooks.Break() {
		h.stopProgram("interrupted")
	}
}

// pollKey takes a queued key, else asks tryKey without waiting.
func (h *Host) pollKey() (b byte, ready bool, halt bool) {
	if k, ok := h.takeKey(); ok {
		return k, true, k == ctrlC
	}
	if h.tryKey == nil {
		return 0, false, false
	}
	b, ready, halt = h.tryKey()
	b = normalizeKey(b)
	return b, ready, halt || ready && b == ctrlC
}
