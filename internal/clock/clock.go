package clock

import (
	"fmt"
	"time"
)

const DefaultHz = 1_023_000

type Clock struct {
	Hz    int
	Sleep func(time.Duration)
	start time.Time
	base  uint64
}

// New returns a clock at DefaultHz.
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

func (c *Clock) Sync(cycles uint64) {
	if c.Hz <= 0 {
		return
	}
	elapsed := cycles - c.base
	want := time.Duration(float64(elapsed) / float64(c.Hz) * float64(time.Second))
	got := time.Since(c.start)
	if want <= got {
		return
	}
	sleep := c.Sleep
	if sleep == nil {
		sleep = time.Sleep
	}
	sleep(want - got)
}
