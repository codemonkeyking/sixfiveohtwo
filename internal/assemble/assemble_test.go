package assemble_test

import (
	"os"
	"path/filepath"
	"strings"
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/assemble"
	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
)

func TestImmediateLDA(t *testing.T) {
	c := cpu.New()
	if _, err := assemble.Assemble(c, "* = $0A00\nLDA #$42\n"); err != nil {
		t.Fatal(err)
	}
	if c.Memory[0x0A00] != 0xa9 || c.Memory[0x0A01] != 0x42 {
		t.Fatalf("%02X %02X", c.Memory[0x0A00], c.Memory[0x0A01])
	}
}

func TestForwardLabel(t *testing.T) {
	c := cpu.New()
	src := "* = $0A00\nBEQ done\nNOP\ndone: RTS\n"
	if _, err := assemble.Assemble(c, src); err != nil {
		t.Fatal(err)
	}
	if c.Memory[0x0A00] != 0xf0 || c.Memory[0x0A01] != 0x01 {
		t.Fatalf("%02X %02X", c.Memory[0x0A00], c.Memory[0x0A01])
	}
}

func TestMacroAndBadSource(t *testing.T) {
	c := cpu.New()
	src := ".macro ldimm val\nLDA #val\n.endmacro\n* = $0200\nldimm $07\n"
	if _, err := assemble.Assemble(c, src); err != nil {
		t.Fatal(err)
	}
	if c.Memory[0x0200] != 0xa9 || c.Memory[0x0201] != 0x07 {
		t.Fatalf("%02X %02X", c.Memory[0x0200], c.Memory[0x0201])
	}
	c.Memory[0x0001] = 0xff
	_, err := assemble.Assemble(c, "QQQ\n")
	if err == nil {
		t.Fatal("expected error")
	}
	if c.Memory[0x0001] != 0xff {
		t.Fatal("memory changed")
	}
}

func TestOrgDotAndByteText(t *testing.T) {
	c := cpu.New()
	src := ".org $1000\nCONST = $02\n.byte $01, CONST\n.text \"Hi\"\n"
	if _, err := assemble.Assemble(c, src); err != nil {
		t.Fatal(err)
	}
	if c.Memory[0x1000] != 1 || c.Memory[0x1001] != 2 || c.Memory[0x1002] != 'H' {
		t.Fatalf("%v", c.Memory[0x1000:0x1004])
	}
}

func TestAddressingModes(t *testing.T) {
	c := cpu.New()
	src := "* = $2000\nLDA $10\nSTA $10,X\nLDX $10,Y\nLDA $1234\nLDA $1234,X\nLDA $1234,Y\nLDA ($10,X)\nLDA ($10),Y\nASL A\nJMP ($1234)\nJSR $3000\nBEQ there\nthere: NOP\nLOWVAL = $80\nLDA #<LOWVAL\nLDA #>$1234\n"
	if _, err := assemble.Assemble(c, src); err != nil {
		t.Fatal(err)
	}
	if c.Memory[0x2000] != 0xa5 {
		t.Fatalf("%02X", c.Memory[0x2000])
	}
}

func TestAssembleErrors(t *testing.T) {
	c := cpu.New()
	if _, err := assemble.Assemble(c, ".macro x\nLDA #$01\n"); err == nil {
		t.Fatal("endmacro")
	}
	if _, err := assemble.Assemble(c, "* = $0A00\nBEQ far\n* = $0B00\nfar: NOP\n"); err == nil {
		t.Fatal("range")
	}
	if _, err := assemble.Assemble(c, "XYZ\n"); err == nil {
		t.Fatal("mnem")
	}
	if _, err := assemble.Assemble(c, "* = $0400\nJMP ($1234)\n"); err != nil {
		t.Fatal(err)
	}
	if _, err := assemble.Assemble(c, "* = $0500\nADC ($20,X)\nSBC ($20),Y\nBIT $20\nBIT $1234\nDEC $20,X\nINC $1234,X\n"); err != nil {
		t.Fatal(err)
	}
	if _, err := assemble.Assemble(c, "\n; only comment\n* = $0600\nNOP\n"); err != nil {
		t.Fatal(err)
	}
	if _, err := assemble.Assemble(c, ".text Hi\n"); err == nil {
		t.Fatal("quoted")
	}
	if _, err := assemble.Assemble(c, "* = nope\n"); err == nil {
		t.Fatal("origin")
	}
	if _, err := assemble.Assemble(c, "* = $0700\nLDA #missing\n"); err == nil {
		t.Fatal("label")
	}
	if _, err := assemble.Assemble(c, "* = $0700\n.byte missing\n"); err == nil {
		t.Fatal("byte")
	}
	if _, err := assemble.Assemble(c, "* = $0700\nTAX #$01\n"); err == nil {
		t.Fatal("imm")
	}
	if _, err := assemble.Assemble(c, "* = $0700\nLDA A\n"); err == nil {
		t.Fatal("acc")
	}
	if _, err := assemble.Assemble(c, "* = $0A00\nLDA 10\nSTA $10,X\nLDX $10,Y\nASL $1234,X\n"); err != nil {
		t.Fatal(err)
	}
	if _, err := assemble.Assemble(c, "* = $0B00\nVALUE = 16\nLDA #VALUE+1\n"); err != nil {
		t.Fatal(err)
	}
	if _, err := assemble.Assemble(c, "* = $0A00\nLDA $10+1\n"); err != nil {
		t.Fatal(err)
	}
}

func TestGOAfterLDA(t *testing.T) {
	c := cpu.New()
	if _, err := assemble.Assemble(c, "* = $A000\nLDA #$42\nRTS\nGO\n"); err != nil {
		t.Fatal(err)
	}
	if c.A != 0x42 {
		t.Fatalf("A %02X", c.A)
	}
}

func TestGOWithAddress(t *testing.T) {
	c := cpu.New()
	if _, err := assemble.Assemble(c, "* = $2000\nLDA #$07\nRTS\nGO $2000\n"); err != nil {
		t.Fatal(err)
	}
	if c.A != 0x07 {
		t.Fatalf("A %02X", c.A)
	}
}

func TestFailedAssembleWithGODoesNotExecute(t *testing.T) {
	c := cpu.New()
	if _, err := assemble.Assemble(c, "* = $A000\nZZZ\nGO\n"); err == nil {
		t.Fatal("expected error")
	}
	if c.A != 0 || c.Memory[0xa000] != 0 {
		t.Fatalf("A %02X mem %02X", c.A, c.Memory[0xa000])
	}
}

func TestNoGOLineDoesNotExecute(t *testing.T) {
	c := cpu.New()
	if _, err := assemble.Assemble(c, "* = $A000\nLDA #$42\nRTS\n"); err != nil {
		t.Fatal(err)
	}
	if c.Memory[0xa000] != 0xa9 || c.A != 0 {
		t.Fatalf("mem %02X A %02X", c.Memory[0xa000], c.A)
	}
}

func TestAssembleReturnsFirstOrigin(t *testing.T) {
	c := cpu.New()
	origin, err := assemble.Assemble(c, "* = $A000\nLDA #$42\n")
	if err != nil {
		t.Fatal(err)
	}
	if origin != 0xa000 {
		t.Fatalf("origin %04X", origin)
	}
	origin, err = assemble.Assemble(c, "LDA #$01\n")
	if err != nil {
		t.Fatal(err)
	}
	if origin != 0x0A00 {
		t.Fatalf("default origin %04X", origin)
	}
}

func TestIncludeSplicesEquals(t *testing.T) {
	dir := t.TempDir()
	if err := os.WriteFile(filepath.Join(dir, "defs.asm"), []byte("IMMVAL = $42\n"), 0o644); err != nil {
		t.Fatal(err)
	}
	path := filepath.Join(dir, "main.asm")
	if err := os.WriteFile(path, []byte("* = $A000\n.include \"defs.asm\"\nLDA #IMMVAL\nRTS\n"), 0o644); err != nil {
		t.Fatal(err)
	}
	c := cpu.New()
	if _, err := assemble.AssembleFile(c, path); err != nil {
		t.Fatal(err)
	}
	if c.Memory[0xa000] != 0xa9 || c.Memory[0xa001] != 0x42 {
		t.Fatalf("%02X %02X", c.Memory[0xa000], c.Memory[0xa001])
	}
	if err := os.WriteFile(filepath.Join(dir, "inner.asm"), []byte("IMMVAL = $07\n"), 0o644); err != nil {
		t.Fatal(err)
	}
	if err := os.WriteFile(filepath.Join(dir, "outer.asm"), []byte(".include \"inner.asm\"\n"), 0o644); err != nil {
		t.Fatal(err)
	}
	nest := filepath.Join(dir, "nest.asm")
	if err := os.WriteFile(nest, []byte("* = $A000\n.include \"outer.asm\"\nLDA #IMMVAL\n"), 0o644); err != nil {
		t.Fatal(err)
	}
	c = cpu.New()
	if _, err := assemble.AssembleFile(c, nest); err != nil {
		t.Fatal(err)
	}
	if c.Memory[0xa001] != 0x07 {
		t.Fatalf("%02X", c.Memory[0xa001])
	}
}

func TestIncludeMissingFails(t *testing.T) {
	c := cpu.New()
	_, err := assemble.Assemble(c, "* = $A000\n.include \"no-such.asm\"\nLDA #$01\n")
	if err == nil {
		t.Fatal("expected error")
	}
	if !strings.Contains(err.Error(), "no-such.asm") {
		t.Fatalf("error %q", err)
	}
	if c.Memory[0xa000] != 0 {
		t.Fatal("memory changed")
	}
	dir := t.TempDir()
	path := filepath.Join(dir, "main.asm")
	if err := os.WriteFile(path, []byte("* = $A000\n.include \"no-such.asm\"\nLDA #$01\n"), 0o644); err != nil {
		t.Fatal(err)
	}
	c = cpu.New()
	_, err = assemble.AssembleFile(c, path)
	if err == nil {
		t.Fatal("expected missing include")
	}
	if !strings.Contains(err.Error(), "no-such.asm") {
		t.Fatalf("error %q", err)
	}
	if c.Memory[0xa000] != 0 {
		t.Fatal("memory changed")
	}
}

func TestIncludeCycleFails(t *testing.T) {
	dir := t.TempDir()
	a := filepath.Join(dir, "a.asm")
	b := filepath.Join(dir, "b.asm")
	if err := os.WriteFile(a, []byte(".include \"b.asm\"\n"), 0o644); err != nil {
		t.Fatal(err)
	}
	if err := os.WriteFile(b, []byte(".include \"a.asm\"\n"), 0o644); err != nil {
		t.Fatal(err)
	}
	c := cpu.New()
	c.Memory[0] = 0xaa
	if _, err := assemble.AssembleFile(c, a); err == nil {
		t.Fatal("expected cycle")
	}
	if c.Memory[0] != 0xaa {
		t.Fatal("memory changed")
	}
}

func TestAssembleRootedResolvesSlashPathsFromTheRoot(t *testing.T) {
	root := t.TempDir()
	if err := os.MkdirAll(filepath.Join(root, "lib"), 0o755); err != nil {
		t.Fatal(err)
	}
	if err := os.MkdirAll(filepath.Join(root, "a", "b"), 0o755); err != nil {
		t.Fatal(err)
	}
	if err := os.WriteFile(filepath.Join(root, "lib", "v.asm"), []byte("VALUE = $42\n"), 0o644); err != nil {
		t.Fatal(err)
	}
	if err := os.WriteFile(filepath.Join(root, "a", "v.asm"), []byte("VALUE = $99\n"), 0o644); err != nil {
		t.Fatal(err)
	}
	dir := filepath.Join(root, "a", "b")
	for _, inc := range []string{"/lib/v.asm", "/../lib/v.asm", "/a/../lib/v.asm"} {
		c := cpu.New()
		if _, err := assemble.AssembleRooted(c, "* = $A000\n.include \""+inc+"\"\nLDA #VALUE\n", dir, root, nil); err != nil {
			t.Fatalf("%s: %v", inc, err)
		}
		if c.Memory[0xa001] != 0x42 {
			t.Fatalf("%s: operand %02X", inc, c.Memory[0xa001])
		}
	}
	// A relative path still resolves from the including file's directory.
	c := cpu.New()
	if _, err := assemble.AssembleRooted(c, "* = $A000\n.include \"../v.asm\"\nLDA #VALUE\n", dir, root, nil); err != nil || c.Memory[0xa001] != 0x99 {
		t.Fatalf("relative: %v %02X", err, c.Memory[0xa001])
	}
	// With no root, a slash path is a host path as before.
	c = cpu.New()
	host := filepath.Join(root, "lib", "v.asm")
	if _, err := assemble.AssembleRooted(c, "* = $A000\n.include \""+host+"\"\nLDA #VALUE\n", dir, "", nil); err != nil || c.Memory[0xa001] != 0x42 {
		t.Fatalf("no root: %v %02X", err, c.Memory[0xa001])
	}
	// A root-absolute path that is not there fails and leaves memory alone.
	c = cpu.New()
	if _, err := assemble.AssembleRooted(c, "* = $A000\n.include \"/nosuch.asm\"\nLDA #1\n", dir, root, nil); err == nil || c.Memory[0xa000] != 0 {
		t.Fatalf("missing: %v", err)
	}
}

func TestCharacterLiterals(t *testing.T) {
	c := cpu.New()
	src := "* = $0A00\nLDA #'H'\nCMP #';' ; note\nLDX #'\"'\nLDY #' '\n.byte 'a',',','''\n.text \"it's;\"\n"
	if _, err := assemble.Assemble(c, src); err != nil {
		t.Fatal(err)
	}
	want := []byte{0xa9, 0x48, 0xc9, 0x3b, 0xa2, 0x22, 0xa0, 0x20, 'a', ',', '\'', 'i', 't', '\'', 's', ';'}
	for i, b := range want {
		if c.Memory[0x0A00+i] != b {
			t.Fatalf("byte %d = %02X, want %02X", i, c.Memory[0x0A00+i], b)
		}
	}
}

func TestMalformedCharacterLiteralLeavesMemory(t *testing.T) {
	for _, lit := range []string{"'HI'", "''", "'é'"} {
		c := cpu.New()
		_, err := assemble.Assemble(c, "* = $0A00\nLDA #"+lit+"\n")
		if err == nil || !strings.Contains(err.Error(), lit) {
			t.Fatalf("%s: err = %v", lit, err)
		}
		if c.Memory[0x0A00] != 0 {
			t.Fatalf("%s: memory changed", lit)
		}
	}
}

func TestMacroCallMustGiveEveryArgument(t *testing.T) {
	c := cpu.New()
	macro := ".macro pair lo, hi\nLDA #lo\nLDX #hi\n.endmacro\n* = $0A00\n"
	for call, want := range map[string]string{
		"pair 1": "macro pair needs 2 arguments, got 1",
		"pair":   "macro pair needs 2 arguments, got 0",
	} {
		_, err := assemble.Assemble(c, macro+call+"\n")
		if err == nil || err.Error() != want {
			t.Errorf("%s: %v, want %s", call, err, want)
		}
		if c.Memory[0x0A00] != 0 {
			t.Errorf("%s: memory changed", call)
		}
	}
	if _, err := assemble.Assemble(c, macro+"pair 1, 2, 3\n"); err != nil || c.Memory[0x0A03] != 2 {
		t.Fatalf("more arguments than parameters: %v", err)
	}
}
