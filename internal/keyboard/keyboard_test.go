package keyboard_test

import (
	"strings"
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
	"github.com/codemonkeyking/sixfiveohtwo/internal/keyboard"
)

func TestFillDigitSetsLatch(t *testing.T) {
	c := cpu.New()
	c.PC = 0xa000
	dev := keyboard.NewDevice(c, strings.NewReader("\x31"))
	if !dev.Fill() {
		t.Fatal("expected fill")
	}
	if c.Memory[0x27] != 0xb1 {
		t.Fatalf("$27=%02X", c.Memory[0x27])
	}
	if c.PC != 0xa000 {
		t.Fatalf("PC=%04X", c.PC)
	}
}

func TestFillSkipsNewline(t *testing.T) {
	c := cpu.New()
	dev := keyboard.NewDevice(c, strings.NewReader("\x0a\x31"))
	if !dev.Fill() {
		t.Fatal("expected fill")
	}
	if c.Memory[0x27] != 0xb1 {
		t.Fatalf("$27=%02X", c.Memory[0x27])
	}
}

func TestFillEOFLeavesLatch(t *testing.T) {
	c := cpu.New()
	dev := keyboard.NewDevice(c, strings.NewReader(""))
	if dev.Fill() {
		t.Fatal("eof filled")
	}
	if c.Memory[0x27] != 0 {
		t.Fatalf("$27=%02X", c.Memory[0x27])
	}
}

type queueSource struct {
	ch chan byte
}

func (q *queueSource) Read() (byte, bool) {
	b, ok := <-q.ch
	return b, ok
}

func (q *queueSource) TryRead() (byte, bool, bool) {
	select {
	case b, ok := <-q.ch:
		if !ok {
			return 0, false, true
		}
		return b, true, false
	default:
		return 0, false, false
	}
}

func TestFillFromWindowSource(t *testing.T) {
	c := cpu.New()
	src := &queueSource{ch: make(chan byte, 1)}
	src.ch <- 0x31
	dev := keyboard.NewDevice(c, strings.NewReader(""))
	dev.SetSource(src)
	if !dev.Fill() {
		t.Fatal("expected fill")
	}
	if c.Memory[0x27] != 0xb1 {
		t.Fatalf("$27=%02X", c.Memory[0x27])
	}
}

func TestFillMuxUsesReader(t *testing.T) {
	c := cpu.New()
	src := &queueSource{ch: make(chan byte)}
	dev := keyboard.NewDevice(c, strings.NewReader("\x31"))
	dev.SetSource(src)
	if !dev.Fill() {
		t.Fatal("expected fill")
	}
	if c.Memory[0x27] != 0xb1 {
		t.Fatalf("$27=%02X", c.Memory[0x27])
	}
}

func TestFillWindowCtrlC(t *testing.T) {
	c := cpu.New()
	src := &queueSource{ch: make(chan byte, 1)}
	src.ch <- 3
	dev := keyboard.NewDevice(c, nil)
	dev.SetSource(src)
	if dev.Fill() {
		t.Fatal("ctrl-c filled")
	}
	if c.Memory[0x27] != 0 {
		t.Fatalf("$27=%02X", c.Memory[0x27])
	}
}

func TestTryFillQueuedKey(t *testing.T) {
	c := cpu.New()
	src := &queueSource{ch: make(chan byte, 1)}
	src.ch <- 0x31
	dev := keyboard.NewDevice(c, nil)
	dev.SetSource(src)
	ok, halt := dev.TryFill()
	if !ok || halt || c.Memory[0x27] != 0xb1 {
		t.Fatalf("ok=%v halt=%v $27=%02X", ok, halt, c.Memory[0x27])
	}
}

func TestTryFillEmpty(t *testing.T) {
	c := cpu.New()
	src := &queueSource{ch: make(chan byte)}
	dev := keyboard.NewDevice(c, nil)
	dev.SetSource(src)
	ok, halt := dev.TryFill()
	if ok || halt || c.Memory[0x27] != 0 {
		t.Fatalf("ok=%v halt=%v $27=%02X", ok, halt, c.Memory[0x27])
	}
}

func TestTryFillCtrlC(t *testing.T) {
	c := cpu.New()
	src := &queueSource{ch: make(chan byte, 1)}
	src.ch <- 3
	dev := keyboard.NewDevice(c, nil)
	dev.SetSource(src)
	ok, halt := dev.TryFill()
	if ok || !halt || c.Memory[0x27] != 0 {
		t.Fatalf("ok=%v halt=%v $27=%02X", ok, halt, c.Memory[0x27])
	}
}

func TestFillCtrlCLeavesLatch(t *testing.T) {
	c := cpu.New()
	dev := keyboard.NewDevice(c, strings.NewReader("\x03"))
	if dev.Fill() {
		t.Fatal("ctrl-c filled")
	}
	if c.Memory[0x27] != 0 {
		t.Fatalf("$27=%02X", c.Memory[0x27])
	}
}

func TestFillKeepsKeyOfTheReadThatLostTheRace(t *testing.T) {
	c := cpu.New()
	src := &queueSource{ch: make(chan byte)}
	dev := keyboard.NewDevice(c, strings.NewReader("1"))
	dev.SetSource(src)
	if !dev.Fill() || c.Memory[0x27] != 0xb1 {
		t.Fatalf("first fill: $27=%02X", c.Memory[0x27])
	}
	c.Memory[0x27] = 0
	done := make(chan bool)
	go func() { done <- dev.Fill() }()
	src.ch <- 'a'
	if !<-done || c.Memory[0x27] != 'a'|0x80 {
		t.Fatalf("second fill lost the window key: $27=%02X", c.Memory[0x27])
	}
}

func TestFillWaitsForWindowKeyAfterStdinEnds(t *testing.T) {
	c := cpu.New()
	src := &queueSource{ch: make(chan byte)}
	dev := keyboard.NewDevice(c, strings.NewReader("")) // stdin ends at once
	dev.SetSource(src)
	done := make(chan bool)
	go func() { done <- dev.Fill() }()
	src.ch <- 'a' // the window key arrives only after stdin has ended
	if !<-done || c.Memory[0x27] != 'a'|0x80 {
		t.Fatalf("first fill: $27=%02X", c.Memory[0x27])
	}
	c.Memory[0x27] = 0
	go func() { done <- dev.Fill() }() // stdin is finished: the window source alone
	src.ch <- 'b'
	if !<-done || c.Memory[0x27] != 'b'|0x80 {
		t.Fatalf("second fill: $27=%02X", c.Memory[0x27])
	}
}

func TestFillWindowCtrlCWithStdinEnded(t *testing.T) {
	c := cpu.New()
	src := &queueSource{ch: make(chan byte, 1)}
	dev := keyboard.NewDevice(c, strings.NewReader(""))
	dev.SetSource(src)
	go func() { src.ch <- 3 }()
	if dev.Fill() || c.Memory[0x27] != 0 {
		t.Fatalf("Ctrl+C filled the latch: $27=%02X", c.Memory[0x27])
	}
}
