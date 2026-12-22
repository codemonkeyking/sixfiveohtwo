package computer_test

import (
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/computer"
	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
)

func TestKernalNamesDriveTheSound(t *testing.T) {
	c := runTimed(t, `
  LDA #$0D
  STA SNDPER
  LDA #$09
  STA SNDPERH
  LDA #SNDON
  STA SNDCTL
  BRK
`)
	if cpu.Load(c, computer.SNDCtl) != 1 || cpu.Load(c, computer.SNDPer) != 0x0d || cpu.Load(c, computer.SNDPerH) != 9 {
		t.Fatal("registers not set")
	}
}
