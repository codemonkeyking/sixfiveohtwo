package clock_test

import (
	"testing"
	"time"

	"github.com/codemonkeyking/sixfiveohtwo/internal/clock"
)

func TestDefaultHz(t *testing.T) {
	c := clock.New()
	if c.Hz != 1_023_000 {
		t.Fatalf("hz %d", c.Hz)
	}
}

func TestSetHz(t *testing.T) {
	c := clock.New()
	if err := c.SetHz(1000); err != nil {
		t.Fatal(err)
	}
	if c.Hz != 1000 {
		t.Fatalf("hz %d", c.Hz)
	}
	if err := c.SetHz(0); err == nil {
		t.Fatal("expected error")
	}
	if c.Hz != 1000 {
		t.Fatalf("rate changed %d", c.Hz)
	}
}

func TestSyncSleepsOneMillisecond(t *testing.T) {
	c := clock.New()
	if err := c.SetHz(1_000_000); err != nil {
		t.Fatal(err)
	}
	var slept time.Duration
	c.Sleep = func(d time.Duration) { slept = d }
	c.Start(0)
	c.Sync(1000)
	if slept < 900*time.Microsecond || slept > 1100*time.Microsecond {
		t.Fatalf("slept %s", slept)
	}
}

func TestSyncNilSleepUsesTimeSleep(t *testing.T) {
	c := clock.New()
	c.Sleep = nil
	if err := c.SetHz(1_000_000_000); err != nil {
		t.Fatal(err)
	}
	c.Start(0)
	c.Sync(1)
}

func TestSyncZeroHzDoesNotSleep(t *testing.T) {
	c := clock.New()
	c.Hz = 0
	c.Sleep = func(time.Duration) { t.Fatal("slept") }
	c.Start(0)
	c.Sync(1000)
}

func TestSyncSkipsWhenHostIsBehind(t *testing.T) {
	c := clock.New()
	if err := c.SetHz(1_000_000); err != nil {
		t.Fatal(err)
	}
	slept := false
	c.Sleep = func(time.Duration) { slept = true }
	c.Start(0)
	time.Sleep(2 * time.Millisecond)
	c.Sync(1000)
	if slept {
		t.Fatal("expected no catch-up sleep")
	}
}

func TestSyncCatchesUpAShortLag(t *testing.T) {
	c, slept := lagging(t, clock.MaxLag/2)
	c.Sync(1000)
	if *slept != 0 {
		t.Fatalf("slept %s while catching up", *slept)
	}
	// The lag is kept: a frame that is half as long still does not wait.
	c.Sync(1000 + uint64(clock.MaxLag/4/time.Microsecond))
	if *slept != 0 {
		t.Fatalf("slept %s, so the lag was dropped", *slept)
	}
}

// The speaker keeps 200 ms in reserve. A stall that uses up most of it has to
// be made good, or the next one breaks the sound.
func TestSyncCatchesUpWhatTheSpeakerCovers(t *testing.T) {
	c, slept := lagging(t, 150*time.Millisecond)
	c.Sync(1000)
	c.Sync(101_000)
	if *slept != 0 {
		t.Fatalf("slept %s, so a 150 ms stall was dropped", *slept)
	}
}

func TestSyncDropsALongLag(t *testing.T) {
	c, slept := lagging(t, 2*clock.MaxLag)
	c.Sync(1000)
	if *slept != 0 {
		t.Fatalf("slept %s while behind", *slept)
	}
	c.Sync(21000)
	if *slept < 5*time.Millisecond || *slept > 20*time.Millisecond {
		t.Fatalf("slept %s for the next 20 ms frame", *slept)
	}
}

// lagging returns a 1 MHz clock whose host is behind by lag.
func lagging(t *testing.T, lag time.Duration) (*clock.Clock, *time.Duration) {
	t.Helper()
	c := clock.New()
	if err := c.SetHz(1_000_000); err != nil {
		t.Fatal(err)
	}
	slept := new(time.Duration)
	c.Sleep = func(d time.Duration) { *slept = d }
	c.Start(0)
	time.Sleep(lag)
	return c, slept
}
