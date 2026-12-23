package sound

// Timeline works out how much of the sample channel's sound is over at a
// cycle (ADR 0122). It knows how many bytes there are, not what they hold, so
// the computer can answer a program while nobody listens, and the renderer,
// which is told the same things at the same cycles, agrees with it.
type Timeline struct {
	size   uint64 // bytes in a sample
	period uint64 // of a sample, in 1/PeriodOne cycles; 0 holds
	have   uint64 // bytes left at cycle since
	since  uint64
	part   uint64 // how long the first sample has sounded, as period
	file   bool   // the bytes are a file's
}

// settle takes the samples that are over at cycle and returns their bytes.
func (t *Timeline) settle(cycle uint64) uint64 {
	var passed uint64
	if cycle > t.since {
		passed = cycle - t.since
	}
	t.since = cycle
	if t.period == 0 || !t.sounds() {
		return 0
	}
	t.part += passed * PeriodOne
	over := min(t.part/t.period, t.have/t.size)
	t.part -= over * t.period
	t.have -= over * t.size
	gone := over * t.size
	if !t.sounds() {
		t.part = 0
		if t.file {
			gone += t.have
			t.have, t.file = 0, false
		}
	}
	return gone
}

func (t *Timeline) sounds() bool { return t.have >= max(t.size, 1) }

// Set takes a new control register and period, and returns the bytes that are
// over.
func (t *Timeline) Set(cycle uint64, control byte, period uint16) uint64 {
	gone := t.settle(cycle)
	t.size = 1
	if control&Sample16 != 0 {
		t.size *= 2
	}
	if control&SampleStereo != 0 {
		t.size *= 2
	}
	t.period = uint64(period)
	if control&SampleRun == 0 {
		t.period = 0
	}
	if t.period != 0 {
		t.part = min(t.part, t.period)
	}
	return gone
}

// Add queues n bytes and returns the bytes that are over.
func (t *Timeline) Add(cycle, n uint64) uint64 {
	gone := t.settle(cycle)
	t.have += n
	return gone
}

// Clear drops everything.
func (t *Timeline) Clear(cycle uint64) {
	t.since, t.have, t.part, t.file = cycle, 0, 0, false
}

// File replaces everything with n bytes of a file.
func (t *Timeline) File(cycle, n uint64) {
	t.Clear(cycle)
	t.have, t.file = n, n > 0
}

// Left is how many bytes of the program's blocks are left.
func (t *Timeline) Left(cycle uint64) uint64 {
	t.settle(cycle)
	if t.file {
		return 0
	}
	return t.have
}

// Busy reports whether a sample is still to be heard.
func (t *Timeline) Busy(cycle uint64) bool {
	t.settle(cycle)
	return t.sounds()
}

// Playing reports whether a file is still to be heard.
func (t *Timeline) Playing(cycle uint64) bool {
	t.settle(cycle)
	return t.file && t.sounds()
}
