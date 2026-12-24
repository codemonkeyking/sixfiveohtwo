package cc_test

import (
	"fmt"
	"os"
	"path/filepath"
	"strings"
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/osfs"
)

// paged builds a program whose functions are each in a segment of their own
// (ADR 0130), with the options given to mcc.
func paged(t *testing.T, options, body string) *shop {
	t.Helper()
	w := workshop(t, source(t, "paged.c", body))
	for _, line := range []string{"cpp bin/prog.c > prog.i", "mcc " + options + " prog.i", "asm prog.asm"} {
		w.enter(line)
	}
	w.image(t)
	return w
}

const alone = "-paged -segsize 1"

// lost is what a program prints when it cannot read a segment.
const lost = "mcc: cannot read the program's segments\n"

func (w *shop) wants(t *testing.T, line, want string) {
	t.Helper()
	if got := w.enter(line); got != line+"\n"+want+"/$ " {
		t.Fatalf("%s: %q, want %q", line, got, want)
	}
}

// A paged program has both hires pages to itself.
func TestPagedProgramDrawsInHires(t *testing.T) {
	t.Parallel()
	w := paged(t, alone, `#include <stdio.h>
#include <go65.h>
static unsigned char row[8];
void left(unsigned char y) { k_hplot(3, y, 7); }
void right(unsigned char y) { left(y); k_hplot(300, y, 9); }
int sum(unsigned y) {
  int n = 0;
  mm_fetch(row, 2, y * 320 + 3, 1);
  n = row[0];
  mm_fetch(row, 2, y * 320 + 300, 1);
  return n + row[0];
}
int main(void) {
  unsigned char y;
  int n = 0;
  for (y = 0; y < 5; ++y) { right(y); n += sum(y); }
  printf("%d\n", n);
  return 0;
}
`)
	var want [4][65536]byte
	for _, n := range []int{2, 3} {
		b := w.m.Bank(n)
		for i := range b {
			b[i] = byte(i*7 + n)
		}
		want[n] = *b
	}
	for y := range 5 {
		want[2][y*320+3], want[2][y*320+300] = 7, 9
	}
	w.wants(t, "./prog", "80\n")
	for _, n := range []int{2, 3} {
		for i, b := range w.m.Bank(n) {
			if b != want[n][i] {
				t.Fatalf("bank %d offset $%04X is $%02X, want $%02X", n, i, b, want[n][i])
			}
		}
	}
}

// The file port, for a program that uses it past the runtime.
const port = `#include <stdio.h>
#include <stdlib.h>
#define CMD (*(volatile unsigned char*)0x08C0)
#define PTHL (*(volatile unsigned char*)0x08C4)
#define PTHH (*(volatile unsigned char*)0x08C5)
int seven(void) { return 7; }
`

func TestPagedProgramKeepsItsImage(t *testing.T) {
	t.Parallel()
	for _, c := range []struct{ name, body, want string }{
		{"after a change of directory", `
int main(void) {
  PTHL = (unsigned)"bin" & 255; PTHH = (unsigned)"bin" >> 8;
  printf("%d\n", seven());
  CMD = 7;
  printf("%d\n", seven());
  return 0;
}`, "7\n7\n"},
		{"after a rename over it", `
int main(void) {
  if (rename("prog.asm", "prog") != 0) { puts("no rename"); }
  printf("%d\n", seven());
  return 0;
}`, "7\n"},
		{"beside three files", `
int main(void) {
  int n = 0;
  while (n < 4 && fopen("prog.i", "r") != NULL) { ++n; }
  printf("%d %d\n", n, seven());
  return 0;
}`, "3 7\n"},
	} {
		t.Run(c.name, func(t *testing.T) {
			t.Parallel()
			w := paged(t, alone, port+c.body)
			got := w.enter("./prog")
			if got, _ = strings.CutPrefix(got, "./prog\n"); !strings.HasPrefix(got, c.want) || strings.Count(got, "\n") != strings.Count(c.want, "\n") {
				t.Fatalf("%q, want %q", got, c.want)
			}
		})
	}
}

// Return and exit give the handle back: a program that calls main again and
// again, without the shell between, does not run out of them.
func TestPagedProgramGivesTheHandleBack(t *testing.T) {
	t.Parallel()
	for name, end := range map[string]string{"return": "return 0;", "exit": "exit(0); return 0;"} {
		t.Run(name, func(t *testing.T) {
			t.Parallel()
			w := paged(t, alone, port+"int main(void) { printf(\"%d\\n\", seven()); "+end+" }\n")
			w.wants(t, "./prog", "7\n")
			asm := filepath.Join(w.root, "prog.asm")
			b, err := os.ReadFile(asm)
			if err != nil {
				t.Fatal(err)
			}
			if !strings.Contains(string(b), "ovfile.asm") {
				t.Fatal("the program has no segment in the file")
			}
			for i := range osfs.Handles {
				if _, _, e := w.fs.OpenFile("prog.asm", osfs.ModeRead); e != osfs.OK {
					t.Fatalf("handle %d is taken: errno %d", i, e)
				}
			}
			w.fs.CloseAll()
		})
	}
}

func TestPagedProgramThatCannotReadItsImage(t *testing.T) {
	t.Parallel()
	t.Run("closed", func(t *testing.T) {
		t.Parallel()
		w := paged(t, alone, "#include <go65.h>\n"+port+`int main(int argc, char** argv) {
  go65_queue("cd /");
  puts("in");
  if (argc > 1) { CMD = 5; }
  printf("%d\n", seven());
  return 0;
}`)
		w.wants(t, "./prog", "in\n7\ncd /\n")
		w.wants(t, "./prog x", "in\n"+lost) // status 1 drops the queued line
	})
	t.Run("from the monitor", func(t *testing.T) {
		t.Parallel()
		w := paged(t, alone, port+`int main(void) { printf("%d\n", seven()); return 0; }`)
		w.enter("mon prog")
		// A program started by GO prints on the screen only.
		run := func() string {
			w.m.CPU.Memory[0x28] = 0
			clear(w.m.Text()[0x0400:0x0b80])
			w.enter("A00G")
			return string(w.m.Text()[0x0400:0x0b80])
		}
		if got := run(); !strings.Contains(got, "7 ") && !strings.Contains(got, "7\x00") {
			t.Fatalf("with the path in place: %q", got)
		}
		for _, path := range []string{"", "nope", "bin", "prog.asm", "bin/mcc"} {
			copy(w.m.CPU.Memory[0x0400:], path+"\x00")
			if got := run(); !strings.Contains(got, strings.TrimSpace(lost)) {
				t.Fatalf("path %q: %q", path, got)
			}
		}
	})
}

// What a call to another segment costs, for ADR 0130: 100 calls between two
// functions of about 16 KB are 200 loads.
func TestSegmentLoadCost(t *testing.T) {
	t.Parallel()
	var b strings.Builder
	b.WriteString("#include <stdio.h>\nint g;\n")
	for _, name := range []string{"far", "near"} {
		body := "if (n == 0) { return 1; }"
		if name == "near" {
			body = "int i; for (i = 0; i < n; ++i) { far(0); } if (n != 0) { return 1; }"
		}
		fmt.Fprintf(&b, "int %s(int n) {\n%s\n%s return 0;\n}\n", name, body, strings.Repeat("g = g + n;\n", 600))
	}
	b.WriteString("int main(void) { near(100); puts(\"done\"); return 0; }\n")
	options := []string{"-overlay", "-paged"}
	var cost [2]int64
	t.Run("run", func(t *testing.T) {
		for i, option := range options {
			t.Run(option, func(t *testing.T) {
				t.Parallel()
				w := paged(t, option+" -segsize 1", b.String())
				start := w.m.CPU.Cycles
				w.wants(t, "./prog", "done\n")
				cost[i] = int64(w.m.CPU.Cycles - start)
				image := w.image(t)
				segments := len(image) - 9 - int(image[4]) - int(image[5])<<8
				t.Logf("%d cycles, three segments of %d bytes in all", cost[i], segments)
			})
		}
	})
	each := (cost[1] - cost[0]) / 200
	t.Logf("a load from the file costs about %d cycles more than one from a bank", each)
	if each > 5000 {
		t.Errorf("%d cycles more for a load", each)
	}
}

// mcc compiled by itself writes what the cc65 build of it writes, with its
// segments in the banks and with all of them in the file.
func TestSelfCompiledMccFromBanksAndFile(t *testing.T) {
	t.Parallel()
	src, err := filepath.Abs(filepath.Join("..", "..", "examples", "bin", "mcc.c"))
	if err != nil {
		t.Fatal(err)
	}
	hello, err := os.ReadFile(filepath.Join("..", "..", "examples", "mcc", "hello.c"))
	if err != nil {
		t.Fatal(err)
	}
	for _, option := range []string{"-overlay", "-paged"} {
		t.Run(option, func(t *testing.T) {
			t.Parallel()
			w := workshop(t, src)
			if err := os.WriteFile(filepath.Join(w.root, "hello.c"), hello, 0o644); err != nil {
				t.Fatal(err)
			}
			w.enter("cpp bin/prog.c > prog.i")
			w.enter("mcc " + option + " prog.i")
			w.enter("asm prog.asm")
			w.image(t)
			read := func() string {
				b, err := os.ReadFile(filepath.Join(w.root, "hello.asm"))
				if err != nil {
					t.Fatalf("%v\n%s", err, w.out.String())
				}
				return string(b)
			}
			w.wants(t, "mcc hello.c", "")
			want := read()
			if err := os.Remove(filepath.Join(w.root, "hello.asm")); err != nil {
				t.Fatal(err)
			}
			start := w.m.CPU.Cycles
			w.wants(t, "./prog hello.c", "")
			t.Logf("%d cycles to compile hello.c", w.m.CPU.Cycles-start)
			if read() != want {
				t.Fatal("the self-compiled mcc writes something else")
			}
		})
	}
}

// #pragma paged and #pragma resident say which functions wait in the file (ADR
// 0131). Calls work in every direction, and only the marked ones are loaded.
func TestPragmaPagesSomeFunctions(t *testing.T) {
	t.Parallel()
	w := paged(t, "", `#pragma resident
#include <stdio.h>
int late(int n);
int twice(int n) { return 2 * n; }
#pragma paged
static const char name[] = "one";
int one(int n) { return twice(n) + 1; }     /* calls what stays */
int both(int n) { return one(n) + late(n); } /* and another segment */
#pragma resident
int calls_paged(int n) { return one(n); }
#pragma paged
int late(int n) { return calls_paged(n) * 100; }  /* through what stays */
#pragma resident
#pragma unheard of
int main(void) {
  int i;
  for (i = 0; i < 3; ++i) { printf("%d %s\n", both(i), name); }
  return 0;
}
`)
	w.wants(t, "./prog", "101 one\n303 one\n505 one\n")
	b, err := os.ReadFile(filepath.Join(w.root, "prog.asm"))
	if err != nil {
		t.Fatal(err)
	}
	asm := string(b)
	for _, want := range []string{"FSEG_one = 6\n", "FSEG_both = 6\n", "FSEG_late = 7\n", "FSEG_main = 255\n", "FSEG_twice = 255\n", "  JSR F_printf\n", "  JSR F_twice\n"} {
		if !strings.Contains(asm, want) {
			t.Errorf("no %q", want)
		}
	}
	if n := strings.Count(asm, "JSR MCFAR"); n != 4 { // both to late, calls_paged to one, late to it, main to both
		t.Errorf("%d far calls", n)
	}
}

func TestPragmaPagedComesFirst(t *testing.T) {
	t.Parallel()
	w := workshop(t, source(t, "p.c", "int f(void) { return 1; }\n#pragma paged\nint main(void) { return 0; }\n"))
	w.enter("cpp bin/prog.c > prog.i")
	if got := w.enter("mcc prog.i"); !strings.Contains(got, "prog.c:2: #pragma after the first function") {
		t.Fatalf("%q", got)
	}
}
