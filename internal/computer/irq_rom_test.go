package computer_test

import (
	"os"
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/assemble"
	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
)

// runTimed assembles program after include/kernal.asm and runs it at $0A00
// until its BRK.
func runTimed(t *testing.T, program string) *cpu.CPU {
	t.Helper()
	names, err := os.ReadFile("../../include/kernal.asm")
	if err != nil {
		t.Fatal(err)
	}
	m := newMachine(t)
	if _, err := assemble.Assemble(m.CPU, string(names)+"\n* = $0A00\n"+program); err != nil {
		t.Fatal(err)
	}
	m.CPU.PC = 0x0a00
	if res := cpu.RunFromMemory(m.CPU, 0xffff, cpu.RunOptions{Limit: 100000}); res.Stop != "brk" {
		t.Fatalf("Stop=%q PC=%04X", res.Stop, m.CPU.PC)
	}
	return m.CPU
}

// Start a 200-cycle timer with an IRQ, then halt until three ticks pass.
const threeTicks = `
  LDA #200
  STA TMRPER
  LDA #0
  STA TMRPERH
  STA $80
  LDA #$03
  STA TMRCTL
  CLI
  LDX #$5A
  LDY #$A5
wait:
  STA TMRHALT
  LDA TMRCNT
  CMP #3
  BCC wait
  SEI
  LDA #$42
  SEC
`

func TestROMRunsTheProgramHandler(t *testing.T) {
	c := runTimed(t, `
  LDA #<tick
  STA TMRVEC
  LDA #>tick
  STA TMRVECH
`+threeTicks+`
  BRK
tick:
  INC $80
  STA TMRSTAT
  RTI
`)
	if c.Memory[0x80] != 3 || c.X != 0x5a || c.Y != 0xa5 || c.S != 0xff {
		t.Fatalf("ticks=%d X=%02X Y=%02X S=%02X", c.Memory[0x80], c.X, c.Y, c.S)
	}
}

func TestROMIgnoresAnIRQWithoutAHandler(t *testing.T) {
	c := runTimed(t, `
  LDA #100
  STA TMRPER
  LDA #0
  STA TMRPERH
  LDA #$03
  STA TMRCTL
  LDA #$42
  LDX #$5A
  LDY #$A5
  SEC
  CLI
  NOP
  LDY TMRCNT
spin:
  CPY TMRCNT
  BEQ spin
  LDY #$A5
  BRK
`)
	if c.A != 0x42 || c.X != 0x5a || c.Y != 0xa5 || c.S != 0xff || c.I {
		t.Fatalf("A=%02X X=%02X Y=%02X S=%02X I=%v", c.A, c.X, c.Y, c.S, c.I)
	}
}

func TestIRQVectorPointsIntoROM(t *testing.T) {
	m := newMachine(t)
	if v := int(m.CPU.Memory[0xffff])<<8 | int(m.CPU.Memory[0xfffe]); v != 0xefa0 {
		t.Fatalf("vector $%04X", v)
	}
}
