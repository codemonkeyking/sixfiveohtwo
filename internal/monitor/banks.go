package monitor

import (
	"fmt"
	"strconv"
	"strings"

	"github.com/codemonkeyking/sixfiveohtwo/internal/computer"
	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
)

// ReqBank asks the host to serve a bank line such as 1/400.44F (ADR 0067).
const ReqBank = 25

// bankRowBytes is how many bytes a bank dump prints per row, as D and
// unprefixed dumps do.
const bankRowBytes = 8

// bankView reads and writes one bank: 0 is main memory through the mapper,
// 1-3 are the aux banks.
type bankView struct {
	n    int
	c    *cpu.CPU
	bank *[65536]byte
}

func (v bankView) load(off uint16) byte {
	if v.bank == nil {
		return cpu.Load(v.c, off)
	}
	return v.bank[off]
}

func (v bankView) store(off uint16, b byte) {
	if v.bank == nil {
		cpu.Store(v.c, off, b)
		return
	}
	v.bank[off] = b
}

// serviceBank prints the rows of a bank line, or the error, through the
// kernal, and clears the request.
func (h *Host) serviceBank(line string) {
	hosted := h.hosted()
	rows, err := h.bankLine(line)
	if err != nil {
		rows = []string{err.Error()}
	}
	for _, row := range rows {
		printChars(h.CPU, row, hosted)
		h.CPU.A = 0x0d
		computer.CallFromMemory(h.CPU, COUT, hosted)
	}
	h.CPU.Memory[computer.ReqByte] = 0
}

// bankLine runs n/start.end, n/addr, or n/addr: bytes and returns the rows
// to print. Registers, cycles, and main memory (except for bank 0
// deposits) are left alone.
func (h *Host) bankLine(line string) ([]string, error) {
	bad := fmt.Errorf("invalid command: %s", line)
	text := strings.TrimSpace(line)
	slash := strings.IndexByte(text, '/')
	if slash != 1 || text[0] < '0' || text[0] > '3' {
		return nil, bad
	}
	v := bankView{n: int(text[0] - '0'), c: h.CPU}
	if v.n > 0 {
		if h.bank == nil {
			return nil, bad
		}
		if v.bank = h.bank(v.n); v.bank == nil {
			return nil, bad
		}
	}
	rest := strings.TrimSpace(text[2:])
	if addrText, data, ok := strings.Cut(rest, ":"); ok {
		addr, err := bankHex(addrText)
		if err != nil {
			return nil, bad
		}
		var bytes []byte
		for _, f := range strings.Fields(data) {
			b, err := strconv.ParseUint(f, 16, 8)
			if err != nil {
				return nil, bad
			}
			bytes = append(bytes, byte(b))
		}
		if len(bytes) == 0 {
			return nil, bad
		}
		for i, b := range bytes {
			v.store(addr+uint16(i), b)
		}
		return nil, nil
	}
	startText, endText, isRange := strings.Cut(rest, ".")
	start, err := bankHex(startText)
	if err != nil {
		return nil, bad
	}
	end := start
	if isRange {
		if end, err = bankHex(endText); err != nil {
			return nil, bad
		}
	}
	count := int(end-start) + 1
	var rows []string
	for addr := start; count > 0; {
		n := min(count, bankRowBytes)
		var b strings.Builder
		fmt.Fprintf(&b, "%d/%04X:", v.n, addr)
		for i := range n {
			fmt.Fprintf(&b, " %02X", v.load(addr+uint16(i)))
		}
		rows = append(rows, b.String())
		addr += uint16(n)
		count -= n
	}
	return rows, nil
}

// bankHex parses a 1-4 digit hex offset.
func bankHex(s string) (uint16, error) {
	s = strings.TrimSpace(s)
	if s == "" || len(s) > 4 {
		return 0, fmt.Errorf("bad offset %q", s)
	}
	v, err := strconv.ParseUint(s, 16, 16)
	return uint16(v), err
}
