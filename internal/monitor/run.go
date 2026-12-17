package monitor

const ctrlC = 0x03

// RunHooks lets the launcher pace a shell program and stop it. Start is
// called when the program starts and again after each key wait, Sync after
// each slice, Break before each slice (true stops the program), and Done
// when the program has returned.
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
