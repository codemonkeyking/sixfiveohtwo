package clock

import (
	"fmt"
	"time"
)

const DefaultHz = 1_023_000

// MaxLag is how far behind real time a program may fall and still catch up.
// It has to stay under the speaker's spare queue (200 ms): a program that
// catches up further fills the queue and then runs in bursts, one for each
// block of samples the sound device takes. It must not be much less either:
// a stall that is dropped is never put back into the queue, so a few of them
// empty it and break the sound.
const MaxLag = 180 * time.Millisecond

type Clock struct {
	Hz    int
	Sleep func(time.Duration)
	start time.Time
	base  uint64
}

func New() *Clock {
	return &Clock{Hz: DefaultHz, Sleep: time.Sleep}
}

func (c *Clock) SetHz(hz int) error {
	if hz <= 0 {
		return fmt.Errorf("invalid clock rate: %d", hz)
	}
	c.Hz = hz
	return nil
}

func (c *Clock) Start(cycles uint64) {
	c.base = cycles
	c.start = time.Now()
}

// Sync sleeps until real time reaches cycles. A program that is late runs on
// without waiting until it catches up, unless it is more than MaxLag late:
// then it goes on at the normal pace from here.
func (c *Clock) Sync(cycles uint64) {
	if c.Hz <= 0 {
		return
	}
	elapsed := cycles - c.base
	want := time.Duration(float64(elapsed) / float64(c.Hz) * float64(time.Second))
	got := time.Since(c.start)
	if want <= got {
		if got-want > MaxLag {
			c.Start(cycles)
		}
		return
	}
	sleep := c.Sleep
	if sleep == nil {
		sleep = time.Sleep
	}
	sleep(want - got)
}
