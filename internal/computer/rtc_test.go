package computer_test

import (
	"testing"
	"time"

	"github.com/codemonkeyking/sixfiveohtwo/internal/computer"
	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
)

func readRTC(m *computer.Computer) [7]byte {
	var v [7]byte
	for i := range v {
		v[i] = cpu.Load(m.CPU, computer.RTCYearL+uint16(i))
	}
	return v
}

func TestRTCSnapshotBytes(t *testing.T) {
	m := newMachine(t)
	m.SetNow(func() time.Time { return time.Date(2026, 12, 14, 9, 5, 7, 0, time.UTC) })
	cpu.Store(m.CPU, computer.RTCSnap, 0)
	want := [7]byte{0xea, 0x07, 12, 14, 9, 5, 7}
	if got := readRTC(m); got != want {
		t.Fatalf("got %v want %v", got, want)
	}
	if v := cpu.Load(m.CPU, computer.RTCSnap); v != 0 {
		t.Fatalf("RTCSnap reads %02X", v)
	}
}

func TestRTCSnapshotStaysConsistent(t *testing.T) {
	m := newMachine(t)
	now := time.Date(2026, 12, 31, 23, 59, 59, 0, time.UTC)
	m.SetNow(func() time.Time { return now })
	cpu.Store(m.CPU, computer.RTCSnap, 1)
	now = now.Add(time.Second)
	want := [7]byte{0xea, 0x07, 12, 31, 23, 59, 59}
	if got := readRTC(m); got != want {
		t.Fatalf("got %v want %v", got, want)
	}
	cpu.Store(m.CPU, computer.RTCSnap, 1)
	if got := readRTC(m); got[0] != 0xeb || got[2] != 1 {
		t.Fatalf("after second snapshot %v", got)
	}
}

func TestRTCZeroBeforeSnapshot(t *testing.T) {
	m := newMachine(t)
	if got := readRTC(m); got != [7]byte{} {
		t.Fatalf("got %v", got)
	}
	if v := cpu.Load(m.CPU, computer.RTCSnap); v != 0 {
		t.Fatalf("RTCSnap %02X", v)
	}
}

func TestRTCFieldsAreReadOnly(t *testing.T) {
	m := newMachine(t)
	m.SetNow(func() time.Time { return time.Date(2026, 12, 14, 9, 5, 7, 0, time.UTC) })
	cpu.Store(m.CPU, computer.RTCSnap, 0)
	cpu.Store(m.CPU, computer.RTCHour, 0x17)
	if v := cpu.Load(m.CPU, computer.RTCHour); v != 9 {
		t.Fatalf("hour %d", v)
	}
}

func TestRTCDefaultSourceAndNeighbors(t *testing.T) {
	m := newMachine(t)
	m.SetNow(nil)
	cpu.Store(m.CPU, computer.RTCSnap, 0)
	if cpu.Load(m.CPU, computer.RTCMonth) == 0 {
		t.Fatal("month is zero with the host clock")
	}
	if cpu.Load(m.CPU, 0x08b8) != 0 || !computer.IsDevice(computer.RTCSec) || computer.IsDevice(0x08b8) {
		t.Fatal("neighbor or IsDevice")
	}
}
