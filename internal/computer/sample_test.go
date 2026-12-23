package computer_test

import (
	"bytes"
	"io"
	"slices"
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/computer"
	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
)

func store16(m *computer.Computer, addr uint16, v int) {
	cpu.Store(m.CPU, addr, byte(v))
	cpu.Store(m.CPU, addr+1, byte(v>>8))
}

// putBlock queues n bytes at addr and returns the command's result.
func putBlock(m *computer.Computer, addr, n int) byte {
	store16(m, computer.SMPPtr, addr)
	store16(m, computer.SMPLen, n)
	cpu.Store(m.CPU, computer.SMPCmd, 1)
	return cpu.Load(m.CPU, computer.SMPCmd)
}

func left(m *computer.Computer) int {
	lo := cpu.Load(m.CPU, computer.SMPLeft)
	return int(lo) | int(cpu.Load(m.CPU, computer.SMPLeftH))<<8
}

func busy(m *computer.Computer) bool { return cpu.Load(m.CPU, computer.SMPCtl)&0x80 != 0 }

// startSamples plays 8-bit mono at 100 cycles a sample.
func startSamples(m *computer.Computer) {
	store16(m, computer.SMPPer, 100*256)
	cpu.Store(m.CPU, computer.SMPCtl, 1)
}

func TestSampleRegistersReadBack(t *testing.T) {
	m := newMachine(t)
	want := []byte{0x07, 0x0f, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0, 0, 0xff, 0xff, 0xff, 0xff, 0xff}
	for i, w := range want {
		a := uint16(0x0940 + i)
		before := m.CPU.Memory
		cpu.Store(m.CPU, a, 0xff) // $FF is no command
		if got := cpu.Load(m.CPU, a); got != w {
			t.Errorf("$%04X reads %02X, want %02X", a, got, w)
		}
		if !computer.IsDevice(a) || m.CPU.Memory != before {
			t.Errorf("a store to $%04X reached memory", a)
		}
	}
	if cpu.Load(newMachine(t).CPU, computer.SMPVol) != 15 {
		t.Error("the level does not power on at 15")
	}
}

func TestQueueBlocks(t *testing.T) {
	m := newMachine(t)
	var got stores
	m.SetSound(&got)
	copy(m.CPU.Memory[0x3000:], []byte{1, 2, 3})
	m.Bank(2)[0x1000] = 99
	cpu.Store(m.CPU, computer.RamRdOn, 0) // the window does not matter
	cycles := m.CPU.Cycles
	if r := putBlock(m, 0x3000, 3); r != 0 || left(m) != 3 || m.CPU.Cycles != cycles {
		t.Fatalf("result %02X, %d left", r, left(m))
	}
	if !slices.Equal(got.block, []byte{1, 2, 3}) {
		t.Fatalf("heard %v", got.block)
	}
	if r := putBlock(m, 0x3000, 7997); r != 0 || left(m) != 8000 {
		t.Fatalf("result %02X, %d left", r, left(m))
	}
	if r := putBlock(m, 0x3000, 256); r != 0xff || left(m) != 8000 {
		t.Fatalf("a block too many: %02X, %d left", r, left(m))
	}
	if r := putBlock(m, 0x3000, 192); r != 0 || left(m) != 8192 || !busy(m) {
		t.Fatalf("a full queue: %02X, %d left", r, left(m))
	}
	cpu.Store(m.CPU, computer.SMPCmd, 9)
	if r := cpu.Load(m.CPU, computer.SMPCmd); r != 0xff || left(m) != 8192 {
		t.Fatalf("an unknown command: %02X, %d left", r, left(m))
	}
	cpu.Store(m.CPU, computer.SMPCmd, 2)
	if r := cpu.Load(m.CPU, computer.SMPCmd); r != 0 || left(m) != 0 || busy(m) {
		t.Fatalf("clear: %02X, %d left", r, left(m))
	}
}

func TestSamplesRunOutWhileNobodyListens(t *testing.T) {
	m := newMachine(t)
	putBlock(m, 0x3000, 600)
	startSamples(m)
	start := m.CPU.Cycles
	for _, c := range []struct {
		after uint64
		left  int
	}{{0, 600}, {99, 600}, {100, 599}, {8800, 512}, {8801, 512}, {8900, 511}, {59_999, 1}, {60_000, 0}} {
		m.CPU.Cycles = start + c.after
		if got := left(m); got != c.left || busy(m) != (c.left > 0) {
			t.Fatalf("after %d: %d left, busy %v", c.after, got, busy(m))
		}
	}
}

func TestSampleCountHighByteIsCaptured(t *testing.T) {
	m := newMachine(t)
	putBlock(m, 0x3000, 256)
	startSamples(m)
	lo := cpu.Load(m.CPU, computer.SMPLeft)
	m.CPU.Cycles += 100 // $0100 becomes $00FF
	if hi := cpu.Load(m.CPU, computer.SMPLeftH); lo != 0 || hi != 1 {
		t.Fatalf("%02X%02X", hi, lo)
	}
}

// openFile is what a fake file device hands over.
type openFile struct {
	io.Reader
	closed int
}

func (f *openFile) Close() error { f.closed++; return nil }

func handOver(m *computer.Computer, h byte, size int) byte {
	cpu.Store(m.CPU, computer.SMPHand, h)
	for i := range 4 {
		cpu.Store(m.CPU, computer.SMPSize+uint16(i), byte(size>>(8*i)))
	}
	cpu.Store(m.CPU, computer.SMPCmd, 3)
	return cpu.Load(m.CPU, computer.SMPCmd)
}

func TestTheDeviceTakesAFile(t *testing.T) {
	m := newMachine(t)
	if r := handOver(m, 2, 10); r != 0xff {
		t.Fatalf("no root: %02X", r)
	}
	file := &openFile{Reader: bytes.NewReader(make([]byte, 10))}
	f := &fakeFiles{take: file, takeSize: 10}
	m.SetFileDev(f)
	startSamples(m)
	putBlock(m, 0x3000, 100)
	if r := handOver(m, 1, 10); r != 0xff || left(m) != 100 {
		t.Fatalf("a bad handle: %02X, %d left", r, left(m))
	}
	var got stores
	m.SetSound(&got)
	if r := handOver(m, 2, 1<<30); r != 0 || !busy(m) || left(m) != 0 {
		t.Fatalf("%02X, busy %v, %d left", r, busy(m), left(m))
	}
	if got.file != file || got.size != 10 {
		t.Fatalf("heard %v, %d", got.file, got.size)
	}
	if r := putBlock(m, 0x3000, 1); r != 0xff || !busy(m) {
		t.Fatalf("a block beside a file: %02X", r)
	}
	start := m.CPU.Cycles
	m.CPU.Cycles = start + 999
	if !busy(m) {
		t.Fatal("over early")
	}
	m.CPU.Cycles = start + 1000
	if busy(m) {
		t.Fatal("not over")
	}
	if r := putBlock(m, 0x3000, 1); r != 0 {
		t.Fatalf("a block after the file: %02X", r)
	}
	// The program can ask for less than the file holds.
	f.take, f.takeSize = &openFile{}, 10
	if handOver(m, 2, 4); got.size != 4 {
		t.Fatalf("size %d", got.size)
	}
}

func TestAnUnheardFileIsClosed(t *testing.T) {
	for name, stop := range map[string]func(*computer.Computer, *fakeFiles){
		"reset": func(m *computer.Computer, _ *fakeFiles) { m.ResetSound() },
		"clear": func(m *computer.Computer, _ *fakeFiles) { cpu.Store(m.CPU, computer.SMPCmd, 2) },
		"another": func(m *computer.Computer, f *fakeFiles) {
			f.take, f.takeSize = &openFile{}, 5
			handOver(m, 2, 5)
		},
	} {
		m := newMachine(t)
		file := &openFile{}
		f := &fakeFiles{take: file, takeSize: 10}
		m.SetFileDev(f)
		handOver(m, 2, 10)
		if file.closed != 0 {
			t.Errorf("%s: closed early", name)
		}
		if stop(m, f); file.closed == 0 {
			t.Errorf("%s: left open", name)
		}
	}
}

func TestResetEmptiesTheQueue(t *testing.T) {
	m := newMachine(t)
	putBlock(m, 0x3000, 100)
	startSamples(m)
	m.ResetSound()
	if left(m) != 0 || cpu.Load(m.CPU, computer.SMPCtl) != 0 || cpu.Load(m.CPU, computer.SMPVol) != 15 {
		t.Fatalf("%d left, control %02X", left(m), cpu.Load(m.CPU, computer.SMPCtl))
	}
}
