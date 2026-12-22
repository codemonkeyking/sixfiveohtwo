package monitor_test

import (
	"strings"
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/computer"
	"github.com/codemonkeyking/sixfiveohtwo/internal/monitor"
)

func TestBankLines(t *testing.T) {
	s := newFileSession(t)
	s.m.Banks[0][0x2000], s.m.Banks[0][0x2001] = 0x48, 0x49
	for i := range 10 {
		s.m.Banks[1][uint16(0xfff8+i)] = byte(i)
	}
	regs := s.enter("R")
	cases := []struct{ line, want string }{
		{"1/2000.2001", "1/2000: 48 49\n"},
		{"1/2000", "1/2000: 48\n"},
		{"2/FFF8.0001", "2/FFF8: 00 01 02 03 04 05 06 07\n2/0000: 08 09\n"},
		{" 1/2000.2000", "1/2000: 48\n"},
		{"4/400", "invalid command: 4/400\n"},
		{"1/G", "invalid command: 1/G\n"},
		{"1/12345", "invalid command: 1/12345\n"},
		{"1/0.G", "invalid command: 1/0.G\n"},
		{"1/0: ZZ", "invalid command: 1/0: ZZ\n"},
		{"1/0:", "invalid command: 1/0:\n"},
		{"1/G: 01", "invalid command: 1/G: 01\n"},
	}
	for _, c := range cases {
		got := s.enter(c.line)
		if !strings.Contains(got, c.want) {
			t.Fatalf("%q: %q want %q", c.line, got, c.want)
		}
	}
	if got := s.enter("R"); got != regs {
		t.Fatalf("registers changed %q want %q", got, regs)
	}
}

func TestBankDeposits(t *testing.T) {
	s := newFileSession(t)
	s.enter("3/FFFF: 0F 10")
	if s.m.Banks[2][0xffff] != 0x0f || s.m.Banks[2][0] != 0x10 || s.m.CPU.Memory[0] != 0 {
		t.Fatalf("bank 3 %02X %02X main %02X", s.m.Banks[2][0xffff], s.m.Banks[2][0], s.m.CPU.Memory[0])
	}
	s.enter("0/A00: A9 42")
	if s.m.CPU.Memory[0xa00] != 0xa9 || s.m.CPU.Memory[0xa01] != 0x42 {
		t.Fatal("bank 0 deposit")
	}
	s.enter("0/F000: 00")
	if got := s.enter("0/F000"); strings.Contains(got, "0/F000: 00") {
		t.Fatalf("ROM written: %q", got)
	}
	if got := s.enter("0/A00.B01"); !strings.Contains(got, "0/0A00: A9 42") {
		t.Fatalf("%q", got)
	}
}

func TestBankLinesNeedNoHostBanks(t *testing.T) {
	m, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	var out strings.Builder
	h := monitor.Attach(m.CPU, &out)
	h.Type("1/0\r")
	if !strings.Contains(out.String(), "1/0000:") || strings.Contains(out.String(), "invalid") {
		t.Fatalf("%q", out.String())
	}
	out.Reset()
	h.Type("0/0\r")
	if !strings.Contains(out.String(), "0/0000:") {
		t.Fatalf("%q", out.String())
	}
}
