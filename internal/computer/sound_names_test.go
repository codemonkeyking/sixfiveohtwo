package computer_test

import (
	"fmt"
	"strings"
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/computer"
	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
	"github.com/codemonkeyking/sixfiveohtwo/internal/sound"
)

// soundNames are the registers as include/kernal.asm names them.
var soundNames = []struct {
	name string
	addr uint16
}{
	{"SNDCTL", computer.SNDCtl}, {"SNDDUTY", computer.SNDDuty}, {"SNDPER", computer.SNDPer},
	{"SNDPERH", computer.SNDPerH}, {"SNDAD", computer.SNDAd}, {"SNDSR", computer.SNDSr},
	{"SNDCTL2", computer.SNDCtl2}, {"SNDDUTY2", computer.SNDDuty2}, {"SNDPER2", computer.SNDPer2},
	{"SNDPER2H", computer.SNDPer2H}, {"SNDAD2", computer.SNDAd2}, {"SNDSR2", computer.SNDSr2},
	{"SNDCTL3", computer.SNDCtl3}, {"SNDDUTY3", computer.SNDDuty3}, {"SNDPER3", computer.SNDPer3},
	{"SNDPER3H", computer.SNDPer3H}, {"SNDAD3", computer.SNDAd3}, {"SNDSR3", computer.SNDSr3},
	{"SNDVOL", computer.SNDVol}, {"SNDFLT", computer.SNDFlt}, {"SNDCUT", computer.SNDCut},
	{"SNDCUTH", computer.SNDCutH}, {"SNDRES", computer.SNDRes}, {"SNDROOM", computer.SNDRoom},
	{"SMPVOL", computer.SMPVol}, {"SMPPER", computer.SMPPer}, {"SMPPERH", computer.SMPPerH},
	{"SMPPTR", computer.SMPPtr}, {"SMPPTRH", computer.SMPPtr + 1}, {"SMPLEN", computer.SMPLen},
	{"SMPLENH", computer.SMPLen + 1}, {"SMPHND", computer.SMPHand}, {"SMPSIZE", computer.SMPSize},
}

func TestKernalNamesDriveTheSound(t *testing.T) {
	var src strings.Builder
	for i, n := range soundNames {
		fmt.Fprintf(&src, "  LDA #%d\n  STA %s\n", i%15+1, n.name)
	}
	c := runTimed(t, src.String()+"  BRK\n")
	for i, n := range soundNames {
		if got := cpu.Load(c, n.addr); got != byte(i%15+1) {
			t.Errorf("%s reads %02X, want %02X", n.name, got, i%15+1)
		}
	}
}

func TestKernalNamesTheSoundBits(t *testing.T) {
	bits := []struct {
		name string
		want byte
	}{
		{"SNDGATE", sound.Gate}, {"SNDSYNC", sound.Sync}, {"SNDRING", sound.Ring}, {"SNDTEST", sound.Test},
		{"SNDTRI", sound.Triangle}, {"SNDSAW", sound.Sawtooth}, {"SNDPUL", sound.Pulse}, {"SNDNOI", sound.Noise},
		{"SNDON", sound.Pulse | sound.Gate},
		{"SNDLOW", sound.LowPass}, {"SNDBAND", sound.BandPass}, {"SNDHIGH", sound.HighPass}, {"SNDMUTE3", sound.Mute3},
		{"SNDSMP", sound.FilterSamples},
		{"SMPRUN", sound.SampleRun}, {"SMP16", sound.Sample16}, {"SMPSTER", sound.SampleStereo}, {"SMPBUSY", sound.SampleBusy},
		{"SMPPUT", sound.SamplePut}, {"SMPCLR", sound.SampleClear}, {"SMPFILE", sound.SampleFile}, {"SMPMP3", sound.SampleMP3},
	}
	for _, b := range bits {
		c := runTimed(t, "  LDA #"+b.name+"\n  STA SNDFLT\n  BRK\n")
		if got := cpu.Load(c, computer.SNDFlt); got != b.want {
			t.Errorf("%s is %02X, want %02X", b.name, got, b.want)
		}
	}
}

func TestKernalNamesTheSampleCommands(t *testing.T) {
	c := runTimed(t, `
  LDA #SMPRUN
  STA SMPCTL
  LDA #3
  STA SMPLEN
  LDA #SMPPUT
  STA SMPCMD
  LDA SMPLEFT
  LDX SMPLEFTH
  BRK
`)
	if c.A != 3 || c.X != 0 {
		t.Fatalf("%02X%02X bytes left", c.X, c.A)
	}
}
