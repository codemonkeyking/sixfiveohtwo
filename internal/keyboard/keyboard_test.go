package keyboard_test

import (
	"strings"
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
	"github.com/codemonkeyking/sixfiveohtwo/internal/keyboard"
)

func TestFillDigitSetsLatch(t *testing.T) {
	c := cpu.New()
	c.PC = 0x0c00
	dev := keyboard.NewDevice(c, strings.NewReader("\x31"))
	if !dev.Fill() {
		t.Fatal("expected fill")
	}
	if c.Memory[0x27] != 0xb1 {
		t.Fatalf("$27=%02X", c.Memory[0x27])
	}
	if c.PC != 0x0c00 {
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
