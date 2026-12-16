package cpu_test

import (
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
)

type write struct {
	addr  uint16
	value byte
}

func TestPushNotifiesStoreHook(t *testing.T) {
	c := cpu.New()
	var got []write
	c.OnStore = func(addr uint16, value byte) { got = append(got, write{addr, value}) }
	c.A = 0x42
	if err := cpu.ExecuteBytes(c, []byte{0x48}); err != nil { // PHA
		t.Fatal(err)
	}
	if len(got) != 1 || got[0] != (write{0x01ff, 0x42}) {
		t.Fatalf("writes %v, want only the push at 01FF", got)
	}
}

func TestPullReadsThroughMapLoad(t *testing.T) {
	c := cpu.New()
	c.MapLoad = func(addr uint16) (byte, bool) {
		if addr == 0x0100 {
			return 0x77, true
		}
		return 0, false
	}
	c.S = 0xff
	if err := cpu.ExecuteBytes(c, []byte{0x68}); err != nil { // PLA
		t.Fatal(err)
	}
	if c.A != 0x77 {
		t.Fatalf("A=%02X", c.A)
	}
}
