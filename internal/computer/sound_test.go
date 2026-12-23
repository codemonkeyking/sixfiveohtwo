package computer_test

import (
	"io"
	"slices"
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/computer"
	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
	"github.com/codemonkeyking/sixfiveohtwo/internal/sound"
	"github.com/codemonkeyking/sixfiveohtwo/internal/soundtest"
)

type soundStore struct {
	cycle uint64
	reg   uint8
	value byte
}

// stores is a sink that keeps what it is told. A reset has register $FF.
type stores struct {
	all   []soundStore
	block []byte // the last one
	file  io.ReadCloser
	size  int64
}

func (s *stores) Store(cycle uint64, reg uint8, value byte) {
	s.all = append(s.all, soundStore{cycle, reg, value})
}

func (s *stores) Reset(cycle uint64) { s.all = append(s.all, soundStore{cycle, 0xff, 0}) }

func (s *stores) Queue(_ uint64, block []byte) { s.block = slices.Clone(block) }

func (s *stores) File(_ uint64, file io.ReadCloser, size int64) { s.file, s.size = file, size }

func TestSoundRegistersReadBack(t *testing.T) {
	m := newMachine(t)
	for a := uint16(computer.SNDCtl); a <= computer.SNDLast; a++ {
		if got, want := cpu.Load(m.CPU, a), sound.PowerOn()[a-computer.SNDCtl]; got != want {
			t.Fatalf("$%04X powers on at %02X, want %02X", a, got, want)
		}
	}
	want := map[uint16]byte{
		0x0900: 0xa5, 0x0901: 0xa5, 0x0902: 0xa5, 0x0903: 0xa5, 0x0904: 0xa5, 0x0905: 0xa5,
		0x0910: 0xa5, 0x0911: 0xa5, 0x0912: 0xa5, 0x0913: 0xa5, 0x0914: 0xa5, 0x0915: 0xa5,
		0x0920: 0xa5, 0x0921: 0xa5, 0x0922: 0xa5, 0x0923: 0xa5, 0x0924: 0xa5, 0x0925: 0xa5,
		0x0930: 0x05, 0x0931: 0xa5, 0x0932: 0xa5, 0x0933: 0xa5, 0x0934: 0x05, 0x0935: 0xa5,
	}
	for a := uint16(0x0900); a <= 0x093f; a++ {
		before := m.CPU.Memory
		cpu.Store(m.CPU, a, 0xa5)
		if got := cpu.Load(m.CPU, a); got != want[a] {
			t.Fatalf("$%04X reads %02X, want %02X", a, got, want[a])
		}
		if !computer.IsDevice(a) {
			t.Fatalf("$%04X is no device", a)
		}
		if m.CPU.Memory != before {
			t.Fatalf("a store to $%04X reached memory", a)
		}
	}
}

func TestAVoicesRegistersAreItsOwn(t *testing.T) {
	m := newMachine(t)
	cpu.Store(m.CPU, computer.SNDPer2, 0x15)
	cpu.Store(m.CPU, computer.SNDPer2H, 0x09)
	for _, a := range []uint16{computer.SNDPer, computer.SNDPerH, computer.SNDPer3, computer.SNDPer3H} {
		if got := cpu.Load(m.CPU, a); got != 0 {
			t.Fatalf("$%04X reads %02X", a, got)
		}
	}
}

func TestTheOldSoundSlotIsFree(t *testing.T) {
	m := newMachine(t)
	var got stores
	m.SetSound(&got)
	for a := uint16(0x08d0); a <= 0x08df; a++ {
		cpu.Store(m.CPU, a, 0xff)
		if v := cpu.Load(m.CPU, a); v != 0 || computer.IsDevice(a) {
			t.Fatalf("$%04X reads %02X", a, v)
		}
	}
	if len(got.all) != 0 {
		t.Fatalf("%v", got.all)
	}
}

func TestTheSinkHearsStoresAtTheirCycle(t *testing.T) {
	m := newMachine(t)
	var got stores
	m.SetSound(&got)
	m.CPU.Cycles = 100
	cpu.Store(m.CPU, computer.SNDPer3H, 9)
	m.CPU.Cycles = 200
	cpu.Store(m.CPU, computer.SNDVol, 0xf7)
	cpu.Store(m.CPU, 0x0906, 1) // unused
	m.CPU.Cycles = 300
	cpu.Store(m.CPU, computer.SNDCtl, 0x41)
	cpu.Store(m.CPU, computer.SNDCtl, 0x41) // the same again is heard too
	want := []soundStore{{100, 0x23, 9}, {200, 0x30, 7}, {300, 0, 0x41}, {300, 0, 0x41}}
	if !slices.Equal(got.all, want) {
		t.Fatalf("%v, want %v", got.all, want)
	}
}

func TestResetSound(t *testing.T) {
	m := newMachine(t)
	m.ResetSound() // nobody listens
	var got stores
	m.SetSound(&got)
	cpu.Store(m.CPU, computer.SNDVol, 3)
	cpu.Store(m.CPU, computer.SNDFlt, 0x11)
	cpu.Store(m.CPU, computer.SNDCtl2, 0x41)
	m.CPU.Cycles = 900
	m.ResetSound()
	if got.all[len(got.all)-1] != (soundStore{900, 0xff, 0}) {
		t.Fatalf("%v", got.all)
	}
	for a := uint16(computer.SNDCtl); a <= computer.SNDLast; a++ {
		if v, want := cpu.Load(m.CPU, a), sound.PowerOn()[a-computer.SNDCtl]; v != want {
			t.Fatalf("$%04X is %02X, want %02X", a, v, want)
		}
	}
}

func TestBeepLeavesTheProcessorAsItWas(t *testing.T) {
	m := newMachine(t)
	var got soundtest.Ear
	m.SetSound(&got)
	c := m.CPU
	c.A, c.X, c.Y, c.S, c.PC, c.Cycles, c.C, c.Z = 1, 2, 3, 0xf0, 0xf000, 77, true, true
	before := *c
	m.Beep()
	if c.A != before.A || c.X != before.X || c.Y != before.Y || c.S != before.S || c.PC != before.PC ||
		c.Cycles != before.Cycles || c.C != before.C || c.Z != before.Z || c.N != before.N {
		t.Fatalf("A=%02X PC=%04X cycles=%d", c.A, c.PC, c.Cycles)
	}
	if n := got.Notes[0]; len(n) != 1 || n[0].Period != 1092 || got.On[0] {
		t.Fatalf("%v", got.Notes)
	}
	// The registers it used are put back.
	if cpu.Load(m.CPU, computer.SNDPer) != 0 {
		t.Fatal("left its period behind")
	}
}
