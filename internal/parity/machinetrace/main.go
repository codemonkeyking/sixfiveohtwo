// Command machinetrace is the Go side of `make parity` for the computer and
// its devices (ADR 0137). crates/computer/examples/machinetrace.rs does the
// same in Rust; see cputrace for the rules.
//
//	machinetrace [-block name] -names kernal.asm -mp3 file.mp3 example.asm ...
package main

import (
	"bytes"
	"flag"
	"fmt"
	"io"
	"os"
	"strconv"
	"strings"
	"time"

	"github.com/codemonkeyking/sixfiveohtwo/internal/computer"
	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
	"github.com/codemonkeyking/sixfiveohtwo/internal/load"
	"github.com/codemonkeyking/sixfiveohtwo/internal/parity/trace"
)

const (
	trafficBlocks = 40
	trafficSteps  = 2000
	digestSteps   = 100
	callCases     = 24
	callLimit     = 400_000
	runStops      = 120
	runSlice      = 50_000
	noReturn      = 0xffff
)

// The registers that random traffic prefers, as the rest of the I/O page is
// mostly empty.
var busy = []uint16{
	computer.RamRdOff, computer.RamRdOn, computer.RamWrtOff, computer.RamWrtOn,
	computer.Page1Sw, computer.Page2Sw, computer.BankSel, computer.BankSel,
	computer.MMBank, computer.MMDBank, computer.MMRows, computer.MMPal,
	computer.TMRCtl, computer.TMRStat, computer.TMRPer, computer.TMRPerH,
	computer.TMRCnt, computer.TMRCntH, computer.TMRHalt,
	computer.SMPCtl, computer.SMPPer, computer.SMPLeft, computer.SMPLeftH,
	computer.StdStat, computer.StdPut, computer.StdGet, computer.RTCSnap,
	computer.FileErr, computer.FileCnt, computer.FileDir, computer.FileSize,
}

func b2i(b bool) int {
	if b {
		return 1
	}
	return 0
}

// host is a file system, a sound listener and a pair of redirected streams.
// It answers at random, and logs what it is asked.
type host struct {
	r       trace.Random
	log     strings.Builder
	out, in bool
	mp3     []byte
	taken   []byte
	changes uint64
}

func (h *host) note(format string, args ...any) { fmt.Fprintf(&h.log, " "+format, args...) }

func (h *host) take() string {
	s := h.log.String()
	h.log.Reset()
	return s
}

func sum(b []byte) string { return fmt.Sprintf("%d:%016X", len(b), trace.Digest(trace.Basis, b)) }

func (h *host) bytes(n uint64) []byte {
	b := make([]byte, n)
	for i := range b {
		b[i] = byte(h.r.Next() >> 32)
	}
	return b
}

// errno fails one call in four.
func (h *host) errno() int {
	if v := h.r.Next(); v%4 == 0 {
		return int(1 + v>>8%200)
	}
	return 0
}

func (h *host) info() computer.FileInfo {
	n := h.r.Below(300)
	v := h.r.Next()
	return computer.FileInfo{
		Name: string(h.bytes(n)), Dir: v%4 == 0, Size: int64(v >> 8 % (1 << 26)), Mtime: int64(v >> 34),
	}
}

func (h *host) Open(path string, mode int) (int, computer.FileInfo, int) {
	h.note("open(%s,%d)", sum([]byte(path)), mode)
	if e := h.errno(); e != 0 {
		return 0, computer.FileInfo{}, e
	}
	return int(h.r.Below(256)), h.info(), 0
}

func (h *host) Read(handle int, buf []byte) (int, int) {
	h.note("read(%d,%d)", handle, len(buf))
	if e := h.errno(); e != 0 {
		return 0, e
	}
	return copy(buf, h.bytes(h.r.Below(uint64(len(buf))+1))), 0
}

func (h *host) Write(handle int, data []byte) int {
	h.note("write(%d,%s)", handle, sum(data))
	return h.errno()
}

func (h *host) Seek(handle int, at int64) int {
	h.note("seek(%d,%d)", handle, at)
	return h.errno()
}

func (h *host) Close(handle int) int {
	h.note("close(%d)", handle)
	return h.errno()
}

func (h *host) CloseAll() { h.note("closeall") }

func (h *host) ReadDir(handle int) (computer.FileInfo, bool, int) {
	h.note("readdir(%d)", handle)
	if e := h.errno(); e != 0 {
		return computer.FileInfo{}, false, e
	}
	if h.r.Below(4) == 0 {
		return computer.FileInfo{}, false, 0
	}
	return h.info(), true, 0
}

func (h *host) Chdir(path string) int {
	h.note("chdir(%s)", sum([]byte(path)))
	return h.errno()
}

func (h *host) Mkdir(path string) int {
	h.note("mkdir(%s)", sum([]byte(path)))
	return h.errno()
}

func (h *host) Cwd() string {
	h.note("cwd")
	return "/" + strings.Repeat("dir/", h.log.Len()%80)
}

func (h *host) Remove(path string) int {
	h.note("remove(%s)", sum([]byte(path)))
	return h.errno()
}

func (h *host) Rename(from, to string) int {
	h.note("rename(%s,%s)", sum([]byte(from)), sum([]byte(to)))
	return h.errno()
}

func (h *host) Stat(path string) (computer.FileInfo, int) {
	h.note("stat(%s)", sum([]byte(path)))
	if e := h.errno(); e != 0 {
		return computer.FileInfo{}, e
	}
	return h.info(), 0
}

type soundFile struct{ *bytes.Reader }

func (soundFile) Close() error { return nil }

func (h *host) Take(handle int) (io.ReadSeekCloser, int64, int) {
	h.note("take(%d)", handle)
	if e := h.errno(); e != 0 {
		return nil, 0, e
	}
	if h.r.Below(2) == 0 {
		h.taken = h.mp3
	} else {
		h.taken = h.bytes(h.r.Below(3000))
	}
	return soundFile{bytes.NewReader(h.taken)}, int64(h.r.Below(5000)), 0
}

func (h *host) Redirects() (bool, bool) { return h.out, h.in }
func (h *host) Put(b byte)              { h.note("put(%02X)", b) }
func (h *host) Get() byte {
	b := byte(h.r.Next() >> 32)
	h.note("get(%02X)", b)
	return b
}

// sink hears the sound device. It is a type of its own because the names of
// its methods meet those of the file system.
type sink struct{ h *host }

func (s sink) Store(cycle uint64, reg uint8, value byte) {
	s.h.note("sound(%d,%02X,%02X)", cycle, reg, value)
}
func (s sink) Reset(cycle uint64) { s.h.note("silence(%d)", cycle) }
func (s sink) Queue(cycle uint64, block []byte) {
	s.h.note("queue(%d,%s)", cycle, sum(block))
}

// File tells the file as it was taken from a decoded one, whose samples may
// differ a little (ADR 0136).
func (s sink) File(cycle uint64, file io.ReadCloser, size int64) {
	head := make([]byte, 64)
	n, _ := io.ReadFull(file, head)
	kind := "decoded"
	if bytes.HasPrefix(s.h.taken, head[:n]) {
		kind = "raw"
	}
	s.h.note("play(%d,%s,%d)", cycle, kind, size)
}

type machine struct {
	*computer.Computer
	host *host
}

// newMachine makes a computer with all services, whose answers come from r.
func newMachine(r *trace.Random, mp3 []byte) machine {
	c, err := computer.New()
	if err != nil {
		panic(err)
	}
	h := &host{r: trace.Random{State: r.Next()}, mp3: mp3}
	c.SetFileDev(h)
	c.SetStdIO(h)
	c.SetSound(sink{h})
	c.SetNow(func() time.Time {
		v := h.r.Next()
		return time.Date(int(1970+v%200), time.Month(1+v>>8%12), int(1+v>>16%28),
			int(v>>24%24), int(v>>32%60), int(v>>40%60), 0, time.UTC)
	})
	// What Rust counts in Devices::picture.
	c.OnVideo = func() { h.changes++ }
	c.CPU.OnStore = func(addr uint16, _ byte) {
		if c.VideoStore(addr) {
			h.changes++
		}
	}
	return machine{c, h}
}

func (m machine) digest() uint64 {
	h := trace.Digest(trace.Basis, m.CPU.Memory[:])
	for i := range m.Banks {
		h = trace.Digest(h, m.Banks[i][:])
	}
	return h
}

func (m machine) state() string {
	c := m.CPU
	return fmt.Sprintf("A=%02X X=%02X Y=%02X S=%02X PC=%04X %d%d%d%d%d%d @%d", c.A, c.X, c.Y, c.S, c.PC,
		b2i(c.N), b2i(c.V), b2i(c.D), b2i(c.I), b2i(c.Z), b2i(c.C), c.Cycles)
}

// scramble fills main memory between the I/O page and the ROM, and the banks.
// One byte in 32 is zero, to end strings.
func (m machine) scramble(r *trace.Random) {
	fill := func(b []byte) {
		for i := range b {
			if v := r.Next(); v%32 != 0 {
				b[i] = byte(v >> 32)
			}
		}
	}
	fill(m.CPU.Memory[computer.IOLast+1 : computer.ROMBase])
	for i := range m.Banks {
		fill(m.Banks[i][:])
	}
}

// register draws an address in the I/O page.
func register(r *trace.Random) uint16 {
	switch v := r.Next(); v % 8 {
	case 0:
		return uint16(computer.IOBase + v>>8%0x200)
	case 1:
		return uint16(computer.MMBase + v>>8%16)
	case 2:
		return uint16(computer.MMRows + v>>8%7)
	case 3:
		return uint16(computer.FileBase + v>>8%16)
	case 4:
		return uint16(computer.SNDCtl + v>>8%0x52)
	default:
		return busy[v>>8%uint64(len(busy))]
	}
}

// value draws what is stored there: a command that exists, most of the time,
// and a length that is short, most of the time.
func value(r *trace.Random, addr uint16) byte {
	v := r.Next()
	b := byte(v >> 32)
	switch addr {
	case computer.MMCmd:
		return byte(v % 12)
	case computer.SMPCmd:
		return byte(v % 6)
	case computer.FileCmd:
		return byte(v % 15)
	case computer.MMBank, computer.MMDBank:
		return byte(v % 5)
	case computer.MMLen + 1, computer.SMPLen + 1:
		if v%32 != 0 {
			return b & 0x03
		}
	case computer.MMOff + 1, computer.MMDst + 1:
		// Near each other, so that source and destination overlap.
		if v%4 != 0 {
			return 0x20 | b&0x01
		}
	}
	return b
}

func (m machine) step(r *trace.Random) string {
	c := m.CPU
	c.Cycles += r.Below(400)
	switch kind := r.Below(100); {
	case kind < 50:
		addr := register(r)
		b := value(r, addr)
		cpu.Store(c, addr, b)
		return fmt.Sprintf("store %04X %02X", addr, b)
	case kind < 60:
		// A command by itself would be rare.
		addr := []uint16{computer.MMCmd, computer.SMPCmd, computer.FileCmd}[r.Below(3)]
		b := value(r, addr)
		cpu.Store(c, addr, b)
		return fmt.Sprintf("command %04X %02X", addr, b)
	case kind < 78:
		addr := register(r)
		return fmt.Sprintf("load %04X %02X", addr, cpu.Load(c, addr))
	case kind < 86:
		addr, b := uint16(r.Next()), byte(r.Next())
		cpu.Store(c, addr, b)
		return fmt.Sprintf("store %04X %02X", addr, b)
	case kind < 94:
		addr := uint16(r.Next())
		return fmt.Sprintf("load %04X %02X", addr, cpu.Load(c, addr))
	case kind < 96:
		v := r.Next()
		m.host.out, m.host.in = v&1 != 0, v&2 != 0
		return "redirect"
	case kind < 97:
		on := r.Below(2) == 0
		m.SetHold(on)
		return fmt.Sprintf("hold %d", b2i(on))
	case kind < 98:
		if r.Below(4) == 0 {
			m.ResetSound()
			return "reset sound"
		}
		return "none"
	case kind < 99:
		if r.Below(4) == 0 {
			m.ResetTimer()
			return "reset timer"
		}
		return "none"
	default:
		c.Cycles += r.Below(1_000_000)
		return "wait"
	}
}

func (m machine) traffic(r *trace.Random, line func(string)) {
	m.scramble(r)
	for i := range trafficSteps {
		what := m.step(r)
		c := m.CPU
		line(fmt.Sprintf("%d %s irq=%d halted=%d std=%02X bank=%02X shown=%d pictures=%d%s", c.Cycles, what,
			b2i(c.IRQ != nil && c.IRQ()), b2i(c.Halted), m.StdStatus(), m.BankSelect(), m.ShownBank(),
			m.host.changes, m.host.take()))
		c.Halted = false
		if i%digestSteps == digestSteps-1 {
			line(fmt.Sprintf("memory %016X", m.digest()))
		}
	}
}

func (m machine) fresh(line func(string)) {
	parts := [][]byte{m.CPU.Memory[:], m.Banks[0][:], m.Banks[1][:], m.Banks[2][:]}
	for i, part := range parts {
		for at := 0; at < len(part); at += 256 {
			line(fmt.Sprintf("%d:%04X %016X", i, at, trace.Digest(trace.Basis, part[at:at+256])))
		}
	}
	for addr := computer.IOBase; addr <= computer.IOLast; addr++ {
		line(fmt.Sprintf("%04X %02X", addr, cpu.Load(m.CPU, uint16(addr))))
	}
	m.Beep()
	line(m.state() + m.host.take())
}

// call enters a routine of the ROM in a random state.
func (m machine) call(r *trace.Random, addr uint16) string {
	c := m.CPU
	m.scramble(r)
	for i := range 0x28 {
		c.Memory[i] = byte(r.Next() >> 32)
	}
	c.Memory[0x24], c.Memory[0x25] = byte(r.Below(81)), byte(r.Below(25))
	c.Memory[0x27] |= 0x80
	v := r.Next()
	c.A, c.X, c.Y = byte(v), byte(v>>8), byte(v>>16)
	c.C, c.V, c.N, c.Z = v>>24&1 != 0, v>>25&1 != 0, v>>26&1 != 0, v>>27&1 != 0
	// Small numbers are where most routines have something to do.
	if v>>28&1 != 0 {
		c.A, c.X, c.Y = c.A&0x0f, c.X&0x0f, c.Y&0x0f
		c.Memory[0x13], c.Memory[0x15] = c.Memory[0x13]&1, c.Memory[0x15]&1
	}
	cpu.Store(c, computer.BankSel, byte(v>>32%8))
	m.host.out, m.host.in = v>>40%4 == 0, v>>42%4 == 0
	before := m.state()
	result := computer.CallFromMemory(c, addr, computer.HostedOptions{Limit: callLimit})
	return fmt.Sprintf("%s -> %s %02X %s pictures=%d memory %016X%s", before, result.Stop, result.Opcode,
		m.state(), m.host.changes, m.digest(), m.host.take())
}

// run plays an example for a while with random keys.
func (m machine) run(r *trace.Random, path string, line func(string)) {
	addr, err := load.File(m.CPU, path)
	if err != nil {
		line(err.Error())
		return
	}
	const keys = "123456789         \r\x08\x15wasdhjkln"
	key := func() byte { return keys[r.Below(uint64(len(keys)))] }
	options := computer.HostedOptions{
		Slice: runSlice, Halts: true, ReadKey: func() (byte, bool) { return key(), true },
	}
	m.CPU.PC = addr
	for range runStops {
		if m.CPU.Memory[0x27] == 0 && r.Below(8) == 0 {
			m.CPU.Memory[0x27] = key() | 0x80
		}
		result := computer.RunHosted(m.CPU, noReturn, options)
		line(fmt.Sprintf("%s %02X %s pictures=%d memory %016X%s", result.Stop, result.Opcode, m.state(),
			m.host.changes, m.digest(), m.host.take()))
		if result.Stop != "slice" && result.Stop != "halt" {
			return
		}
	}
}

type routine struct {
	name string
	addr uint16
}

// routines finds the kernal entries, whose names start with K.
func routines(source string) []routine {
	var found []routine
	for line := range strings.Lines(source) {
		words := strings.Fields(line)
		if len(words) < 3 || words[0][0] != 'K' || words[1] != "=" {
			continue
		}
		if addr, err := strconv.ParseUint(strings.TrimPrefix(words[2], "$"), 16, 16); err == nil && addr >= computer.ROMBase {
			found = append(found, routine{words[0], uint16(addr)})
		}
	}
	return found
}

func start() error {
	only := flag.String("block", "", "print the cases of this block")
	names := flag.String("names", "", "the file that names the kernal entries")
	mp3Path := flag.String("mp3", "", "an MP3 file for the sound device")
	flag.Parse()
	source, err := os.ReadFile(*names)
	if err != nil {
		return err
	}
	mp3, err := os.ReadFile(*mp3Path)
	if err != nil {
		return err
	}
	trace.Run(*only, func(t *trace.Trace) {
		t.Block("new", func(r *trace.Random, line func(string)) { newMachine(r, mp3).fresh(line) })
		for i := range trafficBlocks {
			t.Block(fmt.Sprintf("traffic %d", i), func(r *trace.Random, line func(string)) {
				newMachine(r, mp3).traffic(r, line)
			})
		}
		for _, entry := range routines(string(source)) {
			t.Block("call "+entry.name, func(r *trace.Random, line func(string)) {
				for range callCases {
					line(newMachine(r, mp3).call(r, entry.addr))
				}
			})
		}
		for _, path := range flag.Args() {
			t.Block("run "+path, func(r *trace.Random, line func(string)) { newMachine(r, mp3).run(r, path, line) })
		}
	})
	return nil
}

func main() {
	if err := start(); err != nil {
		fmt.Fprintln(os.Stderr, "machinetrace:", err)
		os.Exit(1)
	}
}
