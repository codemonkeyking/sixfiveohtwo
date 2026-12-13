package computer

import (
	"github.com/codemonkeyking/sixfiveohtwo/internal/assemble"
	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
	"github.com/codemonkeyking/sixfiveohtwo/internal/text"
	"github.com/codemonkeyking/sixfiveohtwo/internal/video"
	"github.com/codemonkeyking/sixfiveohtwo/rom"
)

const (
	RDKEY     = 0xfd0c
	YIELD     = 0xf7f0
	HostLimit = 16777216
)

type Computer struct {
	CPU    *cpu.CPU
	Video  *video.Video
	Aux    [65536]byte
	ramrd  bool
	ramwrt bool
	page2  bool
}

var (
	kernalSource  = rom.Kernal
	monitorSource = rom.Monitor
	editorSource  = rom.Editor
	assembleMem   = assemble.Assemble
)

func New() (*Computer, error) {
	c := cpu.New()
	text.InitPalette(c)
	kernal, err := kernalSource()
	if err != nil {
		return nil, err
	}
	monitor, err := monitorSource()
	if err != nil {
		return nil, err
	}
	if _, err := assembleMem(c, kernal); err != nil {
		return nil, err
	}
	if _, err := assembleMem(c, monitor); err != nil {
		return nil, err
	}
	editor, err := editorSource()
	if err != nil {
		return nil, err
	}
	if _, err := assembleMem(c, editor); err != nil {
		return nil, err
	}
	m := &Computer{CPU: c, Video: video.New()}
	m.attachMapper()
	return m, nil
}

func HostPause(c *cpu.CPU) bool {
	if c.PC == RDKEY && c.Memory[0x27] == 0 {
		return true
	}
	if c.PC == YIELD && c.Memory[0x28] != 0 {
		return true
	}
	return false
}

type HostedOptions struct {
	Limit   int
	Trace   func(*cpu.CPU)
	ReadKey func() (byte, bool)
}

func hostedOptions(options HostedOptions) cpu.RunOptions {
	limit := HostLimit
	if options.Limit != 0 {
		limit = options.Limit
	}
	return cpu.RunOptions{
		Limit: limit,
		Pause: func(c *cpu.CPU) bool {
			if options.Trace != nil {
				options.Trace(c)
			}
			return HostPause(c)
		},
	}
}

func FillKey(c *cpu.CPU, readKey func() (byte, bool)) bool {
	if readKey == nil {
		return false
	}
	key, ok := readKey()
	if !ok {
		return false
	}
	c.Memory[0x27] = key | 0x80
	return true
}

func RunHosted(c *cpu.CPU, resume uint16, options HostedOptions) cpu.Result {
	settings := hostedOptions(options)
	result := cpu.RunFromMemory(c, resume, settings)
	for result.Stop == "pause" && c.PC == RDKEY && c.Memory[0x27] == 0 && FillKey(c, options.ReadKey) {
		result = cpu.RunFromMemory(c, resume, settings)
	}
	return result
}

func CallFromMemory(c *cpu.CPU, addr uint16, options HostedOptions) cpu.Result {
	return cpu.CallFromMemory(c, addr, hostedOptions(options))
}
