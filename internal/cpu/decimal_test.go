package cpu_test

import (
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
)

type decimalCase struct {
	a, m       byte
	carry      bool
	want       byte
	c, z, n, v bool
}

func runDecimal(t *testing.T, op byte, tc decimalCase) *cpu.CPU {
	t.Helper()
	c := cpu.New()
	c.A = tc.a
	c.C = tc.carry
	c.D = true
	if err := cpu.ExecuteBytes(c, []byte{op, tc.m}); err != nil {
		t.Fatal(err)
	}
	return c
}

func checkDecimal(t *testing.T, name string, c *cpu.CPU, tc decimalCase) {
	t.Helper()
	if c.A != tc.want || c.C != tc.c || c.Z != tc.z || c.N != tc.n || c.V != tc.v {
		t.Fatalf("%s %02X,%02X,C=%v: got A=%02X C=%v Z=%v N=%v V=%v want A=%02X C=%v Z=%v N=%v V=%v",
			name, tc.a, tc.m, tc.carry, c.A, c.C, c.Z, c.N, c.V, tc.want, tc.c, tc.z, tc.n, tc.v)
	}
}

func TestDecimalADCVectors(t *testing.T) {
	for _, tc := range []decimalCase{
		{a: 0x09, m: 0x01, want: 0x10},
		{a: 0x12, m: 0x34, want: 0x46},
		{a: 0x58, m: 0x46, carry: true, want: 0x05, c: true, n: true, v: true}, // intermediate $A5
		{a: 0x99, m: 0x01, want: 0x00, c: true, n: true},                       // Z from binary $9A; N from intermediate $A0
		{a: 0x50, m: 0x50, want: 0x00, c: true, n: true, v: true},              // intermediate $A0
		{a: 0x79, m: 0x00, carry: true, want: 0x80, n: true, v: true},
		{a: 0x80, m: 0x80, want: 0x60, c: true, z: true, v: true}, // binary sum $00 sets Z
		{a: 0x0f, m: 0x0f, want: 0x14},                            // invalid BCD digits
	} {
		checkDecimal(t, "ADC", runDecimal(t, 0x69, tc), tc)
	}
}

func TestDecimalSBCVectors(t *testing.T) {
	for _, tc := range []decimalCase{
		{a: 0x46, m: 0x12, carry: true, want: 0x34, c: true},
		{a: 0x40, m: 0x13, carry: true, want: 0x27, c: true},
		{a: 0x32, m: 0x02, want: 0x29, c: true},
		{a: 0x12, m: 0x21, carry: true, want: 0x91, n: true},
		{a: 0x00, m: 0x01, carry: true, want: 0x99, n: true},
		{a: 0x21, m: 0x21, carry: true, want: 0x00, c: true, z: true},
		{a: 0x80, m: 0x01, carry: true, want: 0x79, c: true, v: true},
	} {
		checkDecimal(t, "SBC", runDecimal(t, 0xe9, tc), tc)
	}
}

// refADC and refSBC are the VICE-style NMOS decimal formulas, written
// independently of the Bruce Clark sequences in the opcode package.
func refADC(a, m byte, carry bool) decimalCase {
	ci := 0
	if carry {
		ci = 1
	}
	tmp := int(a&0xf) + int(m&0xf) + ci
	if tmp > 9 {
		tmp += 6
	}
	if tmp <= 0x0f {
		tmp = (tmp & 0xf) + int(a&0xf0) + int(m&0xf0)
	} else {
		tmp = (tmp & 0xf) + int(a&0xf0) + int(m&0xf0) + 0x10
	}
	r := decimalCase{a: a, m: m, carry: carry}
	r.z = byte(int(a)+int(m)+ci) == 0
	r.n = tmp&0x80 != 0
	r.v = (int(a)^tmp)&0x80 != 0 && (a^m)&0x80 == 0
	if tmp&0x1f0 > 0x90 {
		tmp += 0x60
	}
	r.c = tmp&0xff0 > 0xf0
	r.want = byte(tmp)
	return r
}

func refSBC(a, m byte, carry bool) decimalCase {
	bi := 1
	if carry {
		bi = 0
	}
	diff := int(a) - int(m) - bi
	lo := int(a&0xf) - int(m&0xf) - bi
	if lo&0x10 != 0 {
		lo = ((lo - 6) & 0xf) | (int(a&0xf0) - int(m&0xf0) - 0x10)
	} else {
		lo = (lo & 0xf) | (int(a&0xf0) - int(m&0xf0))
	}
	if lo&0x100 != 0 {
		lo -= 0x60
	}
	res := byte(diff)
	return decimalCase{
		a: a, m: m, carry: carry, want: byte(lo),
		c: diff >= 0, z: res == 0, n: res&0x80 != 0,
		v: (a^res)&0x80 != 0 && (a^m)&0x80 != 0,
	}
}

func TestDecimalMatchesReferenceForEveryInput(t *testing.T) {
	c := cpu.New()
	for _, carry := range []bool{false, true} {
		for a := 0; a < 256; a++ {
			for m := 0; m < 256; m++ {
				for _, op := range []byte{0x69, 0xe9} {
					c.PC, c.A, c.C, c.D = 0, byte(a), carry, true
					if err := cpu.ExecuteBytes(c, []byte{op, byte(m)}); err != nil {
						t.Fatal(err)
					}
					want, name := refADC(byte(a), byte(m), carry), "ADC"
					if op == 0xe9 {
						want, name = refSBC(byte(a), byte(m), carry), "SBC"
					}
					checkDecimal(t, name, c, want)
				}
			}
		}
	}
}

func TestDecimalClearKeepsBinary(t *testing.T) {
	c := cpu.New()
	if err := cpu.ExecuteBytes(c, []byte{0xf8, 0xd8, 0xa9, 0x09, 0x18, 0x69, 0x01}); err != nil {
		t.Fatal(err)
	}
	if c.A != 0x0a || c.D {
		t.Fatalf("A=%02X D=%v", c.A, c.D)
	}
}

func TestDecimalADCMemoryModeAndCycles(t *testing.T) {
	c := cpu.New()
	c.Memory[0x2000] = 0x27
	// SED; CLC; LDA #$15; ADC $2000
	if err := cpu.ExecuteBytes(c, []byte{0xf8, 0x18, 0xa9, 0x15, 0x6d, 0x00, 0x20}); err != nil {
		t.Fatal(err)
	}
	if c.A != 0x42 || c.Cycles != 2+2+2+4 {
		t.Fatalf("A=%02X CYC=%d", c.A, c.Cycles)
	}
}
