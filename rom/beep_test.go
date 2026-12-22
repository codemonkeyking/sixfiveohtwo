package rom_test

import (
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/computer"
	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
)

type heard []struct {
	cycle  uint64
	period uint16
}

func (h *heard) Tone(cycle uint64, _ int, period uint16) {
	*h = append(*h, struct {
		cycle  uint64
		period uint16
	}{cycle, period})
}

// The power-on beep is the Apple //e bell: period 1092 for 6 jiffies.
func TestPowerBeep(t *testing.T) {
	m, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	var got heard
	m.SetSound(&got)
	res := cpu.CallFromMemory(m.CPU, computer.PowerBeep, cpu.RunOptions{Limit: computer.HostLimit})
	if res.Stop != "rts" {
		t.Fatalf("stop %q", res.Stop)
	}
	if len(got) != 2 || got[0].period != 1092 || got[1].period != 0 {
		t.Fatalf("%v", got)
	}
	if held := got[1].cycle - got[0].cycle; held < 6*17050 || held > 6*17050+100 {
		t.Fatalf("held %d cycles", held)
	}
	if cpu.Load(m.CPU, computer.SNDCtl) != 0 {
		t.Fatal("left on")
	}
}
