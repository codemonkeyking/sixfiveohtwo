package rom_test

import (
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/computer"
	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
	"github.com/codemonkeyking/sixfiveohtwo/internal/soundtest"
)

// The power-on beep is the Apple //e bell: period 1092 for 6 jiffies.
func TestPowerBeep(t *testing.T) {
	m, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	var got soundtest.Ear
	m.SetSound(&got)
	res := cpu.CallFromMemory(m.CPU, computer.PowerBeep, cpu.RunOptions{Limit: computer.HostLimit})
	if res.Stop != "rts" {
		t.Fatalf("stop %q", res.Stop)
	}
	notes := got.Notes[0]
	if len(notes) != 1 || notes[0].Period != 1092 || got.On[0] {
		t.Fatalf("%v", notes)
	}
	if held := notes[0].End - notes[0].Start; held < 6*17050 || held > 6*17050+100 {
		t.Fatalf("held %d cycles", held)
	}
	if cpu.Load(m.CPU, computer.SNDCtl) != 0 {
		t.Fatal("left on")
	}
}
