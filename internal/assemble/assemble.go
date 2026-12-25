package assemble

import (
	"fmt"
	"os"
	"path"
	"path/filepath"
	"regexp"
	"strconv"
	"strings"

	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
)

var implied = map[string]byte{
	"BRK": 0x00, "CLC": 0x18, "CLD": 0xd8, "CLI": 0x58, "CLV": 0xb8,
	"DEX": 0xca, "DEY": 0x88, "INX": 0xe8, "INY": 0xc8, "NOP": 0xea,
	"PHA": 0x48, "PHP": 0x08, "PLA": 0x68, "PLP": 0x28, "RTI": 0x40,
	"RTS": 0x60, "SEC": 0x38, "SED": 0xf8, "SEI": 0x78, "TAX": 0xaa,
	"TAY": 0xa8, "TSX": 0xba, "TXA": 0x8a, "TXS": 0x9a, "TYA": 0x98,
}

var acc = map[string]byte{"ASL": 0x0a, "LSR": 0x4a, "ROL": 0x2a, "ROR": 0x6a}

var imm = map[string]byte{
	"ADC": 0x69, "AND": 0x29, "CMP": 0xc9, "CPX": 0xe0, "CPY": 0xc0,
	"EOR": 0x49, "LDA": 0xa9, "LDX": 0xa2, "LDY": 0xa0, "ORA": 0x09, "SBC": 0xe9,
}

var zp = map[string]byte{
	"ADC": 0x65, "AND": 0x25, "ASL": 0x06, "BIT": 0x24, "CMP": 0xc5, "CPX": 0xe4,
	"CPY": 0xc4, "DEC": 0xc6, "EOR": 0x45, "INC": 0xe6, "LDA": 0xa5, "LDX": 0xa6,
	"LDY": 0xa4, "LSR": 0x46, "ORA": 0x05, "ROL": 0x26, "ROR": 0x66, "SBC": 0xe5,
	"STA": 0x85, "STX": 0x86, "STY": 0x84,
}

var zpx = map[string]byte{
	"ADC": 0x75, "AND": 0x35, "ASL": 0x16, "CMP": 0xd5, "DEC": 0xd6, "EOR": 0x55,
	"INC": 0xf6, "LDA": 0xb5, "LDY": 0xb4, "LSR": 0x56, "ORA": 0x15, "ROL": 0x36,
	"ROR": 0x76, "SBC": 0xf5, "STA": 0x95, "STY": 0x94,
}

var zpy = map[string]byte{"LDX": 0xb6, "STX": 0x96}

var abs = map[string]byte{
	"ADC": 0x6d, "AND": 0x2d, "ASL": 0x0e, "BIT": 0x2c, "CMP": 0xcd, "CPX": 0xec,
	"CPY": 0xcc, "DEC": 0xce, "EOR": 0x4d, "INC": 0xee, "JMP": 0x4c, "JSR": 0x20,
	"LDA": 0xad, "LDX": 0xae, "LDY": 0xac, "LSR": 0x4e, "ORA": 0x0d, "ROL": 0x2e,
	"ROR": 0x6e, "SBC": 0xed, "STA": 0x8d, "STX": 0x8e, "STY": 0x8c,
}

var absx = map[string]byte{
	"ADC": 0x7d, "AND": 0x3d, "ASL": 0x1e, "CMP": 0xdd, "DEC": 0xde, "EOR": 0x5d,
	"INC": 0xfe, "LDA": 0xbd, "LDY": 0xbc, "LSR": 0x5e, "ORA": 0x1d, "ROL": 0x3e,
	"ROR": 0x7e, "SBC": 0xfd, "STA": 0x9d,
}

var absy = map[string]byte{
	"ADC": 0x79, "AND": 0x39, "CMP": 0xd9, "EOR": 0x59, "LDA": 0xb9, "LDX": 0xbe,
	"ORA": 0x19, "SBC": 0xf9, "STA": 0x99,
}

var indx = map[string]byte{
	"ADC": 0x61, "AND": 0x21, "CMP": 0xc1, "EOR": 0x41, "LDA": 0xa1, "ORA": 0x01,
	"SBC": 0xe1, "STA": 0x81,
}

var indy = map[string]byte{
	"ADC": 0x71, "AND": 0x31, "CMP": 0xd1, "EOR": 0x51, "LDA": 0xb1, "ORA": 0x11,
	"SBC": 0xf1, "STA": 0x91,
}

var rel = map[string]byte{
	"BCC": 0x90, "BCS": 0xb0, "BEQ": 0xf0, "BMI": 0x30, "BNE": 0xd0, "BPL": 0x10,
	"BVC": 0x50, "BVS": 0x70,
}

// Patterns compile once: the assembler runs them on every source line.
var (
	decimalText      = regexp.MustCompile(`^[0-9]+$`)
	spaceRun         = regexp.MustCompile(`\s+`)
	indirectYOperand = regexp.MustCompile(`(?i)^\((.+)\),Y$`)
	indirectXOperand = regexp.MustCompile(`(?i)^\((.+),X\)$`)
	indirectOperand  = regexp.MustCompile(`^\((.+)\)$`)
	indexedXOperand  = regexp.MustCompile(`(?i)^(.+),X$`)
	indexedYOperand  = regexp.MustCompile(`(?i)^(.+),Y$`)
	nonWordRun       = regexp.MustCompile(`([^A-Za-z0-9_]+)`)
	wordOrNonWordRun = regexp.MustCompile(`([^A-Za-z0-9_]+)|([A-Za-z0-9_]+)`)
	macroHeader      = regexp.MustCompile(`(?i)^\.macro\s+(\w+)(.*)$`)
	macroInvoke      = regexp.MustCompile(`^(\w+)(?:\s+(.*))?$`)
	goLine           = regexp.MustCompile(`(?i)^GO(?:\s+(.+))?$`)
	starOrigin       = regexp.MustCompile(`^\*\s*=\s*(.+)$`)
	orgLine          = regexp.MustCompile(`(?i)^\.org\s+(.+)$`)
	equateLine       = regexp.MustCompile(`^(\w+)\s*=\s*(.+)$`)
	byteLine         = regexp.MustCompile(`(?i)^\.byte\s+(.+)$`)
	textLine         = regexp.MustCompile(`(?i)^\.text\s+(.+)$`)
	labeledLine      = regexp.MustCompile(`^(\w+):\s*(.*)$`)
	instructionLine  = regexp.MustCompile(`^([A-Za-z]{3})(?:\s+(.*))?$`)
	labelPrefix      = regexp.MustCompile(`^(\w+):`)
)

// isMnemonic reports whether name is an instruction, in either case. Any other
// name can stand before an = (ADR 0124).
func isMnemonic(name string) bool {
	name = strings.ToUpper(name)
	for _, ops := range []map[string]byte{implied, imm, abs, rel} {
		if _, ok := ops[name]; ok {
			return true
		}
	}
	return false
}

func fail(message string) error {
	return fmt.Errorf("%s", message)
}

// stripComment removes a ; comment and folds each character literal 'c'
// (one printable ASCII character) outside a "string" into its $hex code, so a
// quoted ;, " , space or comma cannot disturb the later splitting.
func stripComment(line string) string {
	var b strings.Builder
	inQuote := false
	for i := 0; i < len(line); i++ {
		ch := line[i]
		switch {
		case ch == '"':
			inQuote = !inQuote
		case ch == ';' && !inQuote:
			return b.String()
		case ch == '\'' && !inQuote && i+2 < len(line) && line[i+2] == '\'' && line[i+1] >= 0x20 && line[i+1] <= 0x7e:
			fmt.Fprintf(&b, "$%02X", line[i+1])
			i += 2
			continue
		}
		b.WriteByte(ch)
	}
	return b.String()
}

func parseNumber(text string) (int, bool) {
	if strings.HasPrefix(text, "$") {
		v, err := strconv.ParseInt(text[1:], 16, 32)
		if err != nil {
			return 0, false
		}
		return int(v), true
	}
	if decimalText.MatchString(text) {
		v, err := strconv.Atoi(text)
		if err != nil {
			return 0, false
		}
		return v, true
	}
	return 0, false
}

func parseValue(text string, labels map[string]int) (int, error, bool) {
	raw := strings.TrimSpace(text)
	mask := 0xffff
	if strings.HasPrefix(raw, "<") {
		mask = 0xff
		raw = raw[1:]
	} else if strings.HasPrefix(raw, ">") {
		mask = 0xff00
		raw = raw[1:]
	}
	base := raw
	extra := 0
	if plus := strings.Index(raw, "+"); plus > 0 {
		base = raw[:plus]
		n, ok := parseNumber(raw[plus+1:])
		if !ok {
			return 0, fail("invalid offset: " + raw), true
		}
		extra = n
	}
	value, ok := parseNumber(base)
	if !ok {
		v, found := labels[base]
		if !found {
			return 0, nil, false
		}
		value = v
	}
	value = (value + extra) & 0xffff
	if mask == 0xff {
		return value & 0xff, nil, true
	}
	if mask == 0xff00 {
		return (value >> 8) & 0xff, nil, true
	}
	return value, nil, true
}

func mustParseValue(text string, labels map[string]int) (int, error) {
	v, err, ok := parseValue(text, labels)
	if err != nil {
		return 0, err
	}
	if !ok {
		return 0, fail("undefined label: " + text)
	}
	return v, nil
}

func decodeQuoted(text string) (string, error) {
	trimmed := strings.TrimSpace(text)
	if len(trimmed) < 2 || trimmed[0] != '"' || trimmed[len(trimmed)-1] != '"' {
		return "", fail("invalid text: " + text)
	}
	return trimmed[1 : len(trimmed)-1], nil
}

type classified struct {
	mode string
	expr string
}

func classifyOperand(operand string) classified {
	if operand == "" {
		return classified{mode: "implied"}
	}
	t := spaceRun.ReplaceAllString(operand, "")
	if t == "A" {
		return classified{mode: "acc"}
	}
	if strings.HasPrefix(t, "#") {
		return classified{expr: t[1:], mode: "imm"}
	}
	if m := indirectYOperand.FindStringSubmatch(t); m != nil {
		return classified{expr: m[1], mode: "indy"}
	}
	if m := indirectXOperand.FindStringSubmatch(t); m != nil {
		return classified{expr: m[1], mode: "indx"}
	}
	if m := indirectOperand.FindStringSubmatch(t); m != nil {
		return classified{expr: m[1], mode: "ind"}
	}
	if m := indexedXOperand.FindStringSubmatch(t); m != nil {
		return classified{expr: m[1], mode: "x"}
	}
	if m := indexedYOperand.FindStringSubmatch(t); m != nil {
		return classified{expr: m[1], mode: "y"}
	}
	return classified{expr: t, mode: "addr"}
}

func isZp(value int) bool {
	return value >= 0 && value <= 0xff
}

type encoded struct {
	size  int
	bytes []byte
}

func encodeOp(mnem, operand string, labels map[string]int, pc uint16, resolve bool) (encoded, error) {
	name := strings.ToUpper(mnem)
	parts := classifyOperand(operand)
	if _, ok := rel[name]; ok {
		if !resolve {
			return encoded{size: 2}, nil
		}
		target, err := mustParseValue(parts.expr, labels)
		if parts.expr == "" {
			target, err = mustParseValue(operand, labels)
		}
		if err != nil {
			return encoded{}, err
		}
		offset := target - int(pc+2)
		if offset < -128 || offset > 127 {
			return encoded{}, fail("branch out of range: " + operand)
		}
		return encoded{bytes: []byte{rel[name], byte(offset)}}, nil
	}
	if parts.mode == "implied" {
		op, ok := implied[name]
		if !ok {
			return encoded{}, fail("unknown mnemonic: " + mnem)
		}
		if !resolve {
			return encoded{size: 1}, nil
		}
		return encoded{bytes: []byte{op}}, nil
	}
	if parts.mode == "acc" {
		op, ok := acc[name]
		if !ok {
			return encoded{}, fail("unknown mnemonic: " + mnem)
		}
		if !resolve {
			return encoded{size: 1}, nil
		}
		return encoded{bytes: []byte{op}}, nil
	}
	if parts.mode == "imm" {
		op, ok := imm[name]
		if !ok {
			return encoded{}, fail("unknown mnemonic: " + mnem)
		}
		if !resolve {
			return encoded{size: 2}, nil
		}
		value, err := mustParseValue(parts.expr, labels)
		if err != nil {
			return encoded{}, err
		}
		return encoded{bytes: []byte{op, byte(value)}}, nil
	}
	if parts.mode == "indx" {
		if !resolve {
			return encoded{size: 2}, nil
		}
		value, err := mustParseValue(parts.expr, labels)
		if err != nil {
			return encoded{}, err
		}
		return encoded{bytes: []byte{indx[name], byte(value)}}, nil
	}
	if parts.mode == "indy" {
		if !resolve {
			return encoded{size: 2}, nil
		}
		value, err := mustParseValue(parts.expr, labels)
		if err != nil {
			return encoded{}, err
		}
		return encoded{bytes: []byte{indy[name], byte(value)}}, nil
	}
	if parts.mode == "ind" {
		if name != "JMP" {
			return encoded{}, fail("unknown mnemonic: " + mnem)
		}
		if !resolve {
			return encoded{size: 3}, nil
		}
		value, err := mustParseValue(parts.expr, labels)
		if err != nil {
			return encoded{}, err
		}
		return encoded{bytes: []byte{0x6c, byte(value), byte(value >> 8)}}, nil
	}
	expr := parts.expr
	if !resolve {
		peek, ok := parseNumber(expr)
		if !ok {
			if v, err, found := parseValue(expr, labels); found && err == nil {
				peek = v
			} else {
				peek = -1
			}
		}
		if parts.mode == "x" {
			if _, has := zpx[name]; has && isZp(peek) {
				return encoded{size: 2}, nil
			}
			return encoded{size: 3}, nil
		}
		if parts.mode == "y" {
			if _, has := zpy[name]; has && isZp(peek) {
				return encoded{size: 2}, nil
			}
			return encoded{size: 3}, nil
		}
		if isZp(peek) {
			if _, has := zp[name]; has && name != "JMP" && name != "JSR" {
				return encoded{size: 2}, nil
			}
		}
		return encoded{size: 3}, nil
	}
	value, err := mustParseValue(expr, labels)
	if err != nil {
		return encoded{}, err
	}
	if parts.mode == "x" {
		if op, has := zpx[name]; has && isZp(value) {
			return encoded{bytes: []byte{op, byte(value)}}, nil
		}
		return encoded{bytes: []byte{absx[name], byte(value), byte(value >> 8)}}, nil
	}
	if parts.mode == "y" {
		if op, has := zpy[name]; has && isZp(value) {
			return encoded{bytes: []byte{op, byte(value)}}, nil
		}
		return encoded{bytes: []byte{absy[name], byte(value), byte(value >> 8)}}, nil
	}
	if op, has := zp[name]; has && isZp(value) && name != "JMP" && name != "JSR" {
		return encoded{bytes: []byte{op, byte(value)}}, nil
	}
	op, has := abs[name]
	if !has {
		return encoded{}, fail("unknown mnemonic: " + mnem)
	}
	return encoded{bytes: []byte{op, byte(value), byte(value >> 8)}}, nil
}

func splitArgs(text string) []string {
	if text == "" {
		return nil
	}
	parts := strings.Split(text, ",")
	out := make([]string, len(parts))
	for i, part := range parts {
		out[i] = strings.TrimSpace(part)
	}
	return out
}

func substitute(line string, names, values []string) string {
	tokens := nonWordRun.Split(line, -1)
	// JS split keeps separators via capturing group. Recreate with FindAll.
	parts := wordOrNonWordRun.FindAllString(line, -1)
	if len(parts) == 0 {
		parts = tokens
	}
	var b strings.Builder
	for _, token := range parts {
		replaced := false
		for i, name := range names {
			if token == name {
				b.WriteString(values[i])
				replaced = true
				break
			}
		}
		if !replaced {
			b.WriteString(token)
		}
	}
	return b.String()
}

type macro struct {
	body   []string
	params []string
}

var endMacro = regexp.MustCompile(`(?i)^\s*\.endmacro\b`)

func expandMacros(lines []string) ([]string, error) {
	macros := map[string]macro{}
	var out []string
	for i := 0; i < len(lines); i++ {
		trimmed := strings.TrimSpace(lines[i])
		macroHdr := macroHeader.FindStringSubmatch(trimmed)
		if macroHdr != nil {
			name := macroHdr[1]
			params := splitArgs(strings.TrimSpace(macroHdr[2]))
			var body []string
			i++
			for i < len(lines) && !endMacro.MatchString(lines[i]) {
				body = append(body, lines[i])
				i++
			}
			if i >= len(lines) {
				return nil, fail("missing .endmacro")
			}
			macros[name] = macro{body: body, params: params}
			continue
		}
		invoke := macroInvoke.FindStringSubmatch(trimmed)
		if invoke != nil {
			if m, ok := macros[invoke[1]]; ok {
				values := splitArgs(invoke[2])
				if len(values) < len(m.params) {
					return nil, fail(fmt.Sprintf("macro %s needs %d arguments, got %d", invoke[1], len(m.params), len(values)))
				}
				for _, bodyLine := range m.body {
					out = append(out, substitute(bodyLine, m.params, values))
				}
				continue
			}
		}
		out = append(out, lines[i])
	}
	return out, nil
}

func normalizeLines(source string) []string {
	raw := strings.Split(source, "\n")
	var lines []string
	for _, line := range raw {
		trimmed := strings.TrimSpace(stripComment(line))
		if trimmed != "" {
			lines = append(lines, trimmed)
		}
	}
	return lines
}

func parseGo(line string) (expr string, ok bool) {
	if m := goLine.FindStringSubmatch(line); m != nil {
		if len(m) > 1 {
			return strings.TrimSpace(m[1]), true
		}
		return "", true
	}
	return "", false
}

var includeLine = regexp.MustCompile(`(?i)^\s*\.include\s+"([^"]+)"\s*$`)

func expandIncludes(source, dir, root string, stack []string, allow func(abs string) bool) (string, error) {
	var b strings.Builder
	for _, line := range strings.Split(source, "\n") {
		trimmed := strings.TrimSpace(stripComment(line))
		m := includeLine.FindStringSubmatch(trimmed)
		if m == nil {
			b.WriteString(line)
			b.WriteByte('\n')
			continue
		}
		inc := m[1]
		resolved := inc
		if root != "" && strings.HasPrefix(inc, "/") {
			// A root-absolute path: Clean keeps "/.." at "/", so it stays inside root.
			resolved = filepath.Join(root, filepath.FromSlash(path.Clean(inc)))
		} else if !filepath.IsAbs(inc) {
			if dir == "" {
				return "", fail("include requires a file path: " + inc)
			}
			resolved = filepath.Join(dir, inc)
		}
		abs, err := filepath.Abs(resolved)
		if err != nil {
			return "", fail("cannot include: " + inc)
		}
		if allow != nil && !allow(abs) {
			return "", fail("include outside the allowed directories: " + inc)
		}
		for _, seen := range stack {
			if seen == abs {
				return "", fail("include cycle: " + inc)
			}
		}
		body, err := os.ReadFile(abs)
		if err != nil {
			return "", fail("cannot include: " + inc)
		}
		inner, err := expandIncludes(string(body), filepath.Dir(abs), root, append(append([]string{}, stack...), abs), allow)
		if err != nil {
			return "", err
		}
		b.WriteString(inner)
		if !strings.HasSuffix(inner, "\n") {
			b.WriteByte('\n')
		}
	}
	return b.String(), nil
}

func parseOrg(line string) string {
	if m := starOrigin.FindStringSubmatch(line); m != nil {
		return m[1]
	}
	if m := orgLine.FindStringSubmatch(line); m != nil {
		return m[1]
	}
	return ""
}

type emit struct {
	bytes    []byte
	pc       uint16
	goOrigin bool
	goAddr   *uint16
}

func emitBytes(line string, labels map[string]int, pc uint16, resolve bool) (emit, error) {
	if expr, isGo := parseGo(line); isGo {
		if !resolve {
			return emit{pc: pc}, nil
		}
		if expr == "" {
			return emit{pc: pc, goOrigin: true}, nil
		}
		addr, err := mustParseValue(expr, labels)
		if err != nil {
			return emit{}, err
		}
		a := uint16(addr)
		return emit{pc: pc, goAddr: &a}, nil
	}
	if orgExpr := parseOrg(line); orgExpr != "" {
		addr, err, ok := parseValue(orgExpr, labels)
		if err != nil {
			return emit{}, err
		}
		if !ok {
			return emit{}, fail("invalid origin: " + line)
		}
		return emit{pc: uint16(addr)}, nil
	}
	if equ := equateLine.FindStringSubmatch(line); equ != nil {
		return emit{pc: pc}, nil
	}
	if byt := byteLine.FindStringSubmatch(line); byt != nil {
		parts := splitArgs(byt[1])
		if !resolve {
			return emit{pc: pc + uint16(len(parts))}, nil
		}
		bytes := make([]byte, len(parts))
		for i, part := range parts {
			value, err := mustParseValue(part, labels)
			if err != nil {
				return emit{}, err
			}
			bytes[i] = byte(value)
		}
		return emit{bytes: bytes, pc: pc + uint16(len(bytes))}, nil
	}
	if textDir := textLine.FindStringSubmatch(line); textDir != nil {
		chars, err := decodeQuoted(textDir[1])
		if err != nil {
			return emit{}, err
		}
		if !resolve {
			return emit{pc: pc + uint16(len(chars))}, nil
		}
		bytes := []byte(chars)
		return emit{bytes: bytes, pc: pc + uint16(len(bytes))}, nil
	}
	rest := line
	if labeled := labeledLine.FindStringSubmatch(rest); labeled != nil {
		rest = strings.TrimSpace(labeled[2])
		if rest == "" {
			return emit{pc: pc}, nil
		}
	}
	inst := instructionLine.FindStringSubmatch(rest)
	if inst == nil {
		return emit{}, fail("unknown mnemonic: " + line)
	}
	operand := ""
	if len(inst) > 2 {
		operand = inst[2]
	}
	encoded, err := encodeOp(inst[1], operand, labels, pc, resolve)
	if err != nil {
		return emit{}, err
	}
	if !resolve {
		return emit{pc: pc + uint16(encoded.size)}, nil
	}
	return emit{bytes: encoded.bytes, pc: pc + uint16(len(encoded.bytes))}, nil
}

// Assemble writes source into cpu memory. On error memory is unchanged.
// The returned origin is the first `* =` / `.org`, or $A000 if none was set.
// Relative .include lines fail: use AssembleFile so paths resolve from the source file.
func Assemble(c *cpu.CPU, source string) (uint16, error) {
	return assembleExpanded(c, source, "", "", nil)
}

// AssembleFile reads path, expands .include relative to that file, then Assemble.
func AssembleFile(c *cpu.CPU, path string) (uint16, error) {
	body, err := os.ReadFile(path)
	if err != nil {
		return 0, err
	}
	abs, err := filepath.Abs(path)
	if err != nil {
		return 0, fail("cannot include: " + path)
	}
	return assembleExpanded(c, string(body), filepath.Dir(abs), "", nil)
}

// AssembleIn assembles source whose .include lines resolve from dir, for
// sources read through something other than a host path (an os.Root).
func AssembleIn(c *cpu.CPU, source, dir string) (uint16, error) {
	return assembleExpanded(c, source, dir, "", nil)
}

// AssembleChecked is AssembleIn with a check on every included file: allow
// receives its absolute host path, and an include it rejects fails the
// assemble. The OS uses it to keep includes inside the mounted root and the
// system include directory.
func AssembleChecked(c *cpu.CPU, source, dir string, allow func(abs string) bool) (uint16, error) {
	return assembleExpanded(c, source, dir, "", allow)
}

// AssembleRooted is AssembleChecked where an .include path starting with "/"
// resolves from the host directory root instead of the host file system
// (ADR 0086). Any other path still resolves from the including file.
func AssembleRooted(c *cpu.CPU, source, dir, root string, allow func(abs string) bool) (uint16, error) {
	return assembleExpanded(c, source, dir, root, allow)
}

// Overlay segments (ADR 0091). A program that is too big for main memory puts
// some of its code after `.overlay n`: the lines are assembled as if they sat
// at OverlayBase, but their bytes come back as segment n instead of going to
// memory, and the OS keeps them in aux memory until the program runs them.
const (
	// OverlayBase is the address of the window every segment runs from.
	OverlayBase = 0x7800
	// OverlaySize is the size of the window and so of the longest segment.
	OverlaySize = 0x4000
)

// Segment is the code of one overlay, as it sits at OverlayBase.
type Segment struct {
	N     int
	Bytes []byte
}

var overlayLine = regexp.MustCompile(`(?i)^\.overlay(?:\s+(\d+))?$`)

// overlayState tracks which section the lines belong to: main memory (seg < 0)
// or a segment, whose position survives a visit to another section.
type overlayState struct {
	seg    int
	mainPC uint16
	segPC  map[int]uint16
}

func newOverlayState() *overlayState {
	return &overlayState{seg: -1, segPC: map[int]uint16{}}
}

// step handles a section line and returns the new pc, or ok false when the
// line is not one. An origin line leaves a segment for main memory.
func (o *overlayState) step(line string, pc uint16) (uint16, bool) {
	if m := overlayLine.FindStringSubmatch(line); m != nil {
		if o.seg >= 0 {
			o.segPC[o.seg] = pc
			pc = o.mainPC
			o.seg = -1
		}
		if m[1] == "" {
			return pc, true
		}
		n, _ := strconv.Atoi(m[1])
		o.mainPC = pc
		o.seg = n
		if at, seen := o.segPC[n]; seen {
			return at, true
		}
		return OverlayBase, true
	}
	if o.seg >= 0 && parseOrg(line) != "" {
		o.segPC[o.seg] = pc
		o.seg = -1
	}
	return pc, false
}

func assembleExpanded(c *cpu.CPU, source, dir, root string, allow func(abs string) bool) (uint16, error) {
	origin, _, err := assembleOverlays(c, source, dir, root, allow, false)
	return origin, err
}

// AssembleOverlays is AssembleRooted for a source that may hold overlay
// segments: it returns them with the origin instead of refusing them.
func AssembleOverlays(c *cpu.CPU, source, dir, root string, allow func(abs string) bool) (uint16, []Segment, error) {
	return assembleOverlays(c, source, dir, root, allow, true)
}

func assembleOverlays(c *cpu.CPU, source, dir, root string, allow func(abs string) bool, segmentsOK bool) (uint16, []Segment, error) {
	snapshot := c.Memory
	expanded, err := expandIncludes(source, dir, root, nil, allow)
	if err != nil {
		return 0, nil, err
	}
	lines, err := expandMacros(normalizeLines(expanded))
	if err != nil {
		return 0, nil, err
	}
	labels := map[string]int{}
	pc := uint16(0)
	// Default origin: programs start at $0A00 (ADR 0067).
	lastOrg := uint16(0x0a00)
	firstOrg := uint16(0x0a00)
	sawOrg := false
	var goAddr *uint16
	ov := newOverlayState()
	for _, line := range lines {
		if next, isSection := ov.step(line, pc); isSection {
			pc = next
			continue
		}
		if equ := equateLine.FindStringSubmatch(line); equ != nil && parseOrg(line) == "" {
			if isMnemonic(equ[1]) {
				return 0, nil, fail("a name cannot be an instruction: " + line)
			}
			value, err := mustParseValue(equ[2], labels)
			if err != nil {
				return 0, nil, fail("invalid constant: " + line)
			}
			labels[equ[1]] = value
			continue
		}
		if labeled := labelPrefix.FindStringSubmatch(line); labeled != nil {
			labels[labeled[1]] = int(pc)
		}
		step, err := emitBytes(line, labels, pc, false)
		if err != nil {
			return 0, nil, err
		}
		pc = step.pc
	}
	pc = 0
	type write struct {
		addr  uint16
		seg   int
		bytes []byte
	}
	var writes []write
	segs := map[int][]byte{}
	ov = newOverlayState()
	for _, line := range lines {
		if next, isSection := ov.step(line, pc); isSection {
			pc = next
			continue
		}
		if orgExpr := parseOrg(line); orgExpr != "" {
			if origin, err, ok := parseValue(orgExpr, labels); err == nil && ok {
				lastOrg = uint16(origin)
				if !sawOrg {
					firstOrg = lastOrg
					sawOrg = true
				}
			}
		}
		step, err := emitBytes(line, labels, pc, true)
		if err != nil {
			c.Memory = snapshot
			return 0, nil, err
		}
		if len(step.bytes) > 0 {
			if ov.seg >= 0 {
				at := int(pc) - OverlayBase
				if at < 0 || at+len(step.bytes) > OverlaySize {
					c.Memory = snapshot
					return 0, nil, fail(fmt.Sprintf("overlay %d exceeds the window", ov.seg))
				}
				buf := segs[ov.seg]
				for len(buf) < at+len(step.bytes) {
					buf = append(buf, 0)
				}
				copy(buf[at:], step.bytes)
				segs[ov.seg] = buf
			} else {
				writes = append(writes, write{addr: pc, seg: -1, bytes: step.bytes})
			}
		}
		if step.goOrigin {
			addr := lastOrg
			goAddr = &addr
		} else if step.goAddr != nil {
			goAddr = step.goAddr
		}
		pc = step.pc
	}
	if len(segs) > 0 && !segmentsOK {
		return 0, nil, fail("overlay segments need the OS loader")
	}
	for _, w := range writes {
		if len(segs) > 0 && int(w.addr) < OverlayBase+OverlaySize && int(w.addr)+len(w.bytes) > OverlayBase {
			return 0, nil, fail(fmt.Sprintf("the program passes the overlay window at $%04X", OverlayBase))
		}
	}
	for _, w := range writes {
		for i, b := range w.bytes {
			snapshot[uint16(int(w.addr)+i)] = b
		}
	}
	c.Memory = snapshot
	if goAddr != nil {
		cpu.CallFromMemory(c, *goAddr, cpu.RunOptions{})
	}
	var out []Segment
	for n := 0; n < 256; n++ {
		if b, ok := segs[n]; ok {
			out = append(out, Segment{N: n, Bytes: b})
		}
	}
	return firstOrg, out, nil
}
