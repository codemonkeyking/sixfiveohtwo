package computer_test

import (
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/computer"
	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
)

type fakeStd struct {
	out, in bool
	put     []byte
	feed    []byte
}

func (f *fakeStd) Redirects() (bool, bool) { return f.out, f.in }
func (f *fakeStd) Put(b byte)              { f.put = append(f.put, b) }
func (f *fakeStd) Get() byte {
	if len(f.feed) == 0 {
		return 0x04
	}
	b := f.feed[0]
	f.feed = f.feed[1:]
	return b
}

func TestStdPortUnwiredReadsZero(t *testing.T) {
	m := newMachine(t)
	c := m.CPU
	cpu.Store(c, computer.StdStat, computer.StdHold)
	cpu.Store(c, computer.StdPut, 'x')
	if v := cpu.Load(c, computer.StdStat); v != 0 {
		t.Fatalf("status %02X", v)
	}
	if v := cpu.Load(c, computer.StdGet); v != 0 {
		t.Fatalf("get %02X", v)
	}
	if c.Memory[computer.StdPut] != 0 {
		t.Fatalf("store reached RAM")
	}
}

func TestStdPortStatusAndHold(t *testing.T) {
	m := newMachine(t)
	c := m.CPU
	f := &fakeStd{out: true, in: true}
	m.SetStdIO(f)
	if v := cpu.Load(c, computer.StdStat); v != computer.StdOut|computer.StdIn {
		t.Fatalf("status %02X", v)
	}
	cpu.Store(c, computer.StdStat, 0xff)
	if v := cpu.Load(c, computer.StdStat); v != computer.StdHold {
		t.Fatalf("held status %02X", v)
	}
	m.ClearHold()
	f.out = false
	if v := cpu.Load(c, computer.StdStat); v != computer.StdIn {
		t.Fatalf("input-only status %02X", v)
	}
	m.SetStdIO(nil)
	if v := cpu.Load(c, computer.StdStat); v != 0 {
		t.Fatalf("unwired status %02X", v)
	}
}

func TestStdPortPutAndGet(t *testing.T) {
	m := newMachine(t)
	c := m.CPU
	f := &fakeStd{out: true, in: true, feed: []byte("a")}
	m.SetStdIO(f)
	cpu.Store(c, computer.StdPut, 'h')
	cpu.Store(c, computer.StdGet, 'z')
	if string(f.put) != "h" {
		t.Fatalf("put %q", f.put)
	}
	if a, b := cpu.Load(c, computer.StdGet), cpu.Load(c, computer.StdGet); a != 'a' || b != 0x04 {
		t.Fatalf("get %02X %02X", a, b)
	}
	if v := cpu.Load(c, computer.StdPut); v != 0 {
		t.Fatalf("put reads %02X", v)
	}
}

func TestStdPortLeavesMemoryManager(t *testing.T) {
	m := newMachine(t)
	if st := mmRun(m, 1, 0x0800, 0x0400, 1, 0, 0, computer.MMStash); st != computer.MMOK {
		t.Fatalf("mm status %02X", st)
	}
}

const chroutJSR = 0xffd2

func callK(m *computer.Computer, addr uint16, a byte) {
	m.CPU.A = a
	cpu.CallFromMemory(m.CPU, addr, cpu.RunOptions{Limit: 200000})
}

func TestKernalOutputRedirect(t *testing.T) {
	m := newMachine(t)
	f := &fakeStd{out: true}
	m.SetStdIO(f)
	tb := m.Text()
	before := tb[0x0400]
	callK(m, chroutJSR, 'h')
	callK(m, coutJSR, 'i')
	callK(m, coutJSR, 0x0d)
	callK(m, coutJSR, 0x08)
	if string(f.put) != "hi\r\b" {
		t.Fatalf("put %q", f.put)
	}
	if m.CPU.A != 0x08 {
		t.Fatalf("A %02X", m.CPU.A)
	}
	wantCursor(t, m.CPU, 0, 0)
	if tb[0x0400] != before {
		t.Fatal("screen changed")
	}
	// Hold reaches the screen.
	cpu.Store(m.CPU, computer.StdStat, computer.StdHold)
	callK(m, coutJSR, 'x')
	if len(f.put) != 4 || tb[0x0400] != 'x' {
		t.Fatalf("held put %q glyph %02X", f.put, tb[0x0400])
	}
}

func TestKernalInputRedirect(t *testing.T) {
	m := newMachine(t)
	f := &fakeStd{in: true, feed: []byte("a")}
	m.SetStdIO(f)
	m.CPU.Memory[0x27] = 0x80 | 'k'
	callK(m, computer.RDKEY, 0)
	if m.CPU.A != 'a' || m.CPU.X != 0 {
		t.Fatalf("A %02X X %02X", m.CPU.A, m.CPU.X)
	}
	callK(m, computer.RDKEY, 0)
	if m.CPU.A != 0x04 {
		t.Fatalf("end A %02X", m.CPU.A)
	}
	if m.CPU.Memory[0x27] != 0x80|'k' {
		t.Fatal("latch changed")
	}
	cpu.Store(m.CPU, computer.StdStat, computer.StdHold)
	callK(m, computer.RDKEY, 0)
	if m.CPU.A != 'k' {
		t.Fatalf("held A %02X", m.CPU.A)
	}
}
