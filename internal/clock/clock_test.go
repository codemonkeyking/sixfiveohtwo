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
