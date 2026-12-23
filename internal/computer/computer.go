package computer

import (
	"sync"
	"time"

	"github.com/codemonkeyking/sixfiveohtwo/internal/assemble"
	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
	"github.com/codemonkeyking/sixfiveohtwo/internal/sound"
	"github.com/codemonkeyking/sixfiveohtwo/internal/text"
	"github.com/codemonkeyking/sixfiveohtwo/internal/video"
	"github.com/codemonkeyking/sixfiveohtwo/rom"
)

const (
	RDKEY = 0xfd0c
	// KeyWait is where RDKEY reads the key latch, after its standard-input
	// check (ADR 0068). The host pauses here for a key.
	KeyWait   = 0xfd11
	YIELD     = 0xf7f0
	HostLimit = 16777216

	// ReqByte is the zero-page byte the monitor and shell store a host
	// request in before they call YIELD (ADR 0063). It is not VIDMOD ($28).
	ReqByte = 0x93
)

type Computer struct {
	CPU   *cpu.CPU
	Video *video.Video
	// Banks are the three aux banks: text, hires page 1, hires page 2.
	Banks [3][65536]byte
	// OnVideo, when set, is called after a memory-manager command changes
	// the text page, the palette, or the shown hires page.
	OnVideo func()
	ramrd   bool
	ramwrt  bool
	page2   bool
	banksel byte
	mm      memoryManager
	stdio   StdIO
	hold    bool
	now     func() time.Time
	rtc     [RTCLast - RTCSnap + 1]byte
	fdev    FileDev
	freg    [FileLast - FileBase + 1]byte
	timer   timer
	sound   soundDevice
}

var (
	kernalSource  = rom.Kernal
	monitorSource = rom.Monitor
	shellSource   = rom.Shell
	monExtSource  = rom.MonExt
	assembleMem   = assemble.Assemble
)

// romImage is memory after the four ROM sources are assembled, built once
// because every New would otherwise assemble them again.
var romImage = sync.OnceValues(assembleROM)

func assembleROM() (*[65536]byte, error) {
	c := cpu.New()
	for _, source := range []func() (string, error){kernalSource, monitorSource, shellSource, monExtSource} {
		text, err := source()
		if err != nil {
			return nil, err
		}
		if _, err := assembleMem(c, text); err != nil {
			return nil, err
		}
	}
	return &c.Memory, nil
}

func New() (*Computer, error) {
	image, err := romImage()
	if err != nil {
		return nil, err
	}
	c := cpu.New()
	c.Memory = *image
	m := &Computer{CPU: c, Video: video.New(), banksel: BankSelReset}
	m.sound.regs = sound.PowerOn()
	text.InitPalette(m.Text())
	text.InitFont(m.Text())
	m.attachMapper()
	return m, nil
}

func HostPause(c *cpu.CPU) bool {
	if c.PC == KeyWait && c.Memory[0x27] == 0 {
		return true
	}
	if c.PC == YIELD && c.Memory[ReqByte] != 0 {
		return true
	}
	return false
}

type HostedOptions struct {
	Limit int
	// Slice, when not 0, returns a "slice" stop after that many
	// instructions so long firmware work (a large D listing) can go on
	// across calls instead of reaching Limit.
	Slice int
	// Halts returns a "halt" stop each time the program halts on the timer,
	// so the host can pace it (ADR 0113).
	Halts   bool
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
		Slice: options.Slice,
		Halts: options.Halts,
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
	for result.Stop == "pause" && c.PC == KeyWait && c.Memory[0x27] == 0 && FillKey(c, options.ReadKey) {
		result = cpu.RunFromMemory(c, resume, settings)
	}
	return result
}

func CallFromMemory(c *cpu.CPU, addr uint16, options HostedOptions) cpu.Result {
	return cpu.CallFromMemory(c, addr, hostedOptions(options))
}
