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

// isBCD reports whether both nibbles of b are decimal digits.
func isBCD(b byte) bool { return b&0xf <= 9 && b>>4 <= 9 }

func bcdValue(b byte) int { return int(b>>4)*10 + int(b&0xf) }

func bcdByte(v int) byte { return byte(v/10%10)<<4 | byte(v%10) }

// TestDecimalValidBCDIsDecimalArithmetic checks every pair of valid BCD
// operands against plain integer arithmetic: the result is the sum or
// difference modulo 100, and C is the decimal carry or the absence of a
// decimal borrow. Nothing here depends on how the processor derives it.
func TestDecimalValidBCDIsDecimalArithmetic(t *testing.T) {
	for _, carry := range []bool{false, true} {
		cin := 0
		if carry {
			cin = 1
		}
		for a := 0; a < 256; a++ {
			for m := 0; m < 256; m++ {
				if !isBCD(byte(a)) || !isBCD(byte(m)) {
					continue
				}
				sum := bcdValue(byte(a)) + bcdValue(byte(m)) + cin
				c := runDecimal(t, 0x69, decimalCase{a: byte(a), m: byte(m), carry: carry})
				if c.A != bcdByte(sum) || c.C != (sum >= 100) {
					t.Fatalf("ADC %02X+%02X C=%v: got A=%02X C=%v, want %02X C=%v",
						a, m, carry, c.A, c.C, bcdByte(sum), sum >= 100)
				}
				diff := bcdValue(byte(a)) - bcdValue(byte(m)) - (1 - cin)
				c = runDecimal(t, 0xe9, decimalCase{a: byte(a), m: byte(m), carry: carry})
				if c.A != bcdByte(diff+100) || c.C != (diff >= 0) {
					t.Fatalf("SBC %02X-%02X C=%v: got A=%02X C=%v, want %02X C=%v",
						a, m, carry, c.A, c.C, bcdByte(diff+100), diff >= 0)
				}
			}
		}
	}
}

// TestDecimalFlagsFollowBinaryResult pins the NMOS rule for every input,
// valid BCD or not: SBC leaves N, V, Z and C exactly as the binary
// subtraction would, and ADC's Z flag is that of the binary sum.
func TestDecimalFlagsFollowBinaryResult(t *testing.T) {
	for _, carry := range []bool{false, true} {
		for a := 0; a < 256; a++ {
			for m := 0; m < 256; m++ {
				for _, op := range []byte{0x69, 0xe9} {
					bin := cpu.New()
					bin.A, bin.C = byte(a), carry
					if err := cpu.ExecuteBytes(bin, []byte{op, byte(m)}); err != nil {
						t.Fatal(err)
					}
					dec := runDecimal(t, op, decimalCase{a: byte(a), m: byte(m), carry: carry})
					if dec.Z != bin.Z {
						t.Fatalf("op %02X %02X,%02X C=%v: Z=%v, binary Z=%v", op, a, m, carry, dec.Z, bin.Z)
					}
					if op == 0xe9 && (dec.N != bin.N || dec.V != bin.V || dec.C != bin.C) {
						t.Fatalf("SBC %02X,%02X C=%v: N=%v V=%v C=%v, binary N=%v V=%v C=%v",
							a, m, carry, dec.N, dec.V, dec.C, bin.N, bin.V, bin.C)
					}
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
