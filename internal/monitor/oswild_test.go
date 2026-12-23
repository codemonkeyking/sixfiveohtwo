package monitor_test

import (
	"fmt"
	"os"
	"path/filepath"
	"strings"
	"testing"
)

// echoAsm prints its argument text and a new line, as examples/bin/echo.asm.
const echoAsm = `.include "@INC@/kernal.asm"
.include "@INC@/os.asm"
* = $0A00
  LDY #0
next:
  LDA (ARGPTR),Y
  BEQ done
  JSR $FDED
  INY
  BNE next
done:
  LDA #$0D
  JMP $FDED
`

// withEcho makes a root with /bin/echo and the empty files names; a name
// that ends in / is a directory.
func withEcho(names ...string) map[string]string {
	files := map[string]string{"bin/echo.asm": echoAsm}
	for _, name := range names {
		files[name] = ""
	}
	return files
}

func (s *osSession) exists(name string) bool {
	_, err := os.Lstat(filepath.Join(s.dir, name))
	return err == nil
}

func (s *osSession) count(dir string) int {
	s.t.Helper()
	entries, err := os.ReadDir(filepath.Join(s.dir, dir))
	if err != nil {
		s.t.Fatal(err)
	}
	return len(entries)
}

func TestShellTakesMoreThanEightWords(t *testing.T) {
	names := []string{"f0", "f1", "f2", "f3", "f4", "f5", "f6", "f7", "f8", "f9"}
	s := newOS(t, withEcho(names...))
	line := "rm " + strings.Join(names, " ")
	s.want(line, line+"\n/$ ")
	for _, name := range names {
		if s.exists(name) {
			t.Fatalf("%s is still there", name)
		}
	}
	// 126 words after a name of three letters fill the 254 characters.
	line = "cat" + strings.Repeat(" x", 124) + " y"
	if got := s.enter(line); strings.Count(got, "cat: x: ") != 124 || !strings.HasSuffix(got, "cat: y: No such file or directory\n/$ ") {
		t.Fatalf("126 words: %q", got)
	}
}

// The image loader uses $0700, so the shell's words must not be there.
func TestShellWordsSurviveTheLoader(t *testing.T) {
	image := "\x00\x0a" + string([]byte{0xa0, 0x00, 0xb1, 0xae, 0xf0, 0x06, 0x20, 0xed, 0xfd, 0xc8, 0xd0, 0xf6, 0x60})
	s := newOS(t, map[string]string{"bin/say": image})
	s.want("say one two", "say one two\none two\n/$ ")
}

func TestWildcardsMatch(t *testing.T) {
	for _, c := range []struct{ names, pattern, want string }{
		{"a b c", "d/*", "a b c"},
		{"a.asm b.asm c.txt", "d/*.asm", "a.asm b.asm"},
		{"ab ac ba", "d/a*", "ab ac"},
		{"abc axbyc ab xabc", "d/a*b*c", "abc axbyc"},
		{"a b", "d/**", "a b"},
		{"a b ab", "d/?", "a b"},
		{"a1 a2 a10 a", "d/a?", "a1 a2"},
		{"a ab", "d/*?", "a ab"},
		{"a ab", "d/?*?", "ab"},
		{"a ab", "d/ab?*", ""},
		{"aab.ab ab.abc", "d/*ab", "aab.ab"},
		{"mississippi", "d/m*iss*ppi", "mississippi"},
		{"a b", "d/x*", ""},
		{".hidden a", "d/*", "a"},
		{".hidden .x a", "d/.*", ".hidden .x"},
		{"< > | <a", "d/*", "<a"},
	} {
		t.Run(c.pattern+" in "+c.names, func(t *testing.T) {
			files := withEcho("d/")
			for _, name := range strings.Fields(c.names) {
				files["d/"+name] = ""
			}
			want := c.pattern
			if c.want != "" {
				want = "d/" + strings.Join(strings.Fields(c.want), " d/")
			}
			newOS(t, files).want("echo "+c.pattern, "echo "+c.pattern+"\n"+want+"\n/$ ")
		})
	}
}

func TestWildcardsInPaths(t *testing.T) {
	s := newOS(t, withEcho("a.c", "b.c", "src/x.c", "src/sub/", "z"))
	for line, want := range map[string]string{
		"echo *":             "a.c b.c bin src z",
		"echo *.c z *.c":     "a.c b.c z a.c b.c",
		"echo /*.c":          "/a.c /b.c",
		"echo /src/*":        "/src/sub /src/x.c",
		"echo ./*.c":         "./a.c ./b.c",
		"echo src/*.c a*":    "src/x.c a.c",
		"echo */x.c":         "*/x.c",
		"echo s*/*":          "s*/*",
		"echo none/*":        "none/*",
		"echo z/*":           "z/*",
		"ech? hi":            "",
		"/bin/ech*.asm a?c":  "a.c",
		"echo no  wildcards": "no  wildcards",
	} {
		if want == "" {
			want = "ech?: command not found"
		}
		s.want(line, line+"\n"+want+"\n/$ ")
	}
	s.want("cd src", "cd src\n/src$ ")
	s.want("echo * ../*.c", "echo * ../*.c\nsub x.c ../a.c ../b.c\n/src$ ")
}

func TestWildcardsSkipNamesWithASpace(t *testing.T) {
	s := newOS(t, withEcho("d/a b", "d/a", "d/c"))
	s.want("rm d/*", "rm d/*\n/$ ")
	if !s.exists("d/a b") || s.count("d") != 1 {
		t.Fatalf("%d left", s.count("d"))
	}
	s.want("rm d/*.o", "rm d/*.o\nrm: d/*.o: No such file or directory\n/$ ")
}

func TestWildcardsInPipelines(t *testing.T) {
	s := newOS(t, map[string]string{"a.txt": "1\n", "b.txt": "2\n", "bin/": ""})
	s.want("cat *.txt | cat > all.txt", "cat *.txt | cat > all.txt\n/$ ")
	if got := s.file("all.txt"); got != "1\n2\n" {
		t.Fatalf("all.txt %q", got)
	}
	s.want("cat < a.txt | cat b*.txt", "cat < a.txt | cat b*.txt\n2\n/$ ")
}

// fits makes n files in d so that "rm d/* pad" is exactly size characters.
func fits(t *testing.T, size int) (*osSession, string) {
	t.Helper()
	files := map[string]string{"bin/": ""}
	n := 20
	for i := range n {
		files[fmt.Sprintf("d/file%02d", i)] = ""
	}
	used := len("rm") + n*len(" d/file00")
	return newOS(t, files), "rm d/* " + strings.Repeat("p", size-used-1)
}

func TestWildcardsThatDoNotFitRunNothing(t *testing.T) {
	s, line := fits(t, 254)
	if got := s.enter(line); strings.Contains(got, "too many") || s.count("d") != 0 {
		t.Fatalf("254 characters: %q, %d left", got, s.count("d"))
	}
	for _, after := range []string{"", " > out", " | cat > out"} {
		s, line = fits(t, 255-len(after))
		s.want(line+after, line+after+"\ntoo many arguments\n/$ ")
		if s.count("d") != 20 || s.exists("out") {
			t.Fatalf("%q: %d left", after, s.count("d"))
		}
	}
	// In a later stage it stops the first one too.
	s, line = fits(t, 254)
	s.want("rm d/file00 | "+line, "rm d/file00 | "+line+"\ntoo many arguments\n/$ ")
	if s.count("d") != 20 {
		t.Fatalf("%d left", s.count("d"))
	}
}

func TestWildcardsThatDoNotFitDropTheQueue(t *testing.T) {
	files := map[string]string{"bin/q.asm": queueProg([]string{"rm d/*", "mkdir made"}, "")}
	for i := range 60 {
		files[fmt.Sprintf("d/file%04d", i)] = ""
	}
	s := newOS(t, files)
	if got := s.enter("q"); !strings.Contains(got, "too many arguments") || s.exists("made") || s.count("d") != 60 {
		t.Fatalf("%q", got)
	}
}

// A source file is built in the machine through the queue, whose lines hold
// 79 characters.
func TestALineTooLongForTheQueueSaysSo(t *testing.T) {
	tool := "\x00\x0a\x60"
	files := map[string]string{"p.asm": "  RTS\n", "bin/run": tool, "bin/cc": tool, "bin/asm": tool}
	for _, name := range numberedNames("file", 12) {
		files["d/"+name] = ""
	}
	s := newOS(t, files)
	s.fs.NativeBuild = true
	s.want("./p.asm one", "./p.asm one\nrun /p.asm one\n/$ ")
	s.want("./p.asm d/*", "./p.asm d/*\ntoo many arguments\n/$ ")
}

func TestRedirectTakesNoWildcard(t *testing.T) {
	s := newOS(t, map[string]string{"a": "1", "bin/": ""})
	for _, line := range []string{"ls > *.txt", "cat < ?", "cat a | cat > *", "ls > bin/?"} {
		s.want(line, line+"\nmisplaced wildcard\n/$ ")
	}
	if s.count(".") != 2 || s.count("bin") != 1 {
		t.Fatal("a file was made")
	}
}

func TestLsTakesSeveralPaths(t *testing.T) {
	long := strings.Repeat("n", 39)
	s := newOS(t, map[string]string{"a.asm": "1", "b.asm": "22", "z": "", "d/x": "", "d/y": "", "e/": "", "bin/": "", long: ""})
	for _, c := range []struct{ line, want string }{
		{"ls *.asm", "a.asm  b.asm\n"},
		{"ls d z", "z\nd:\nx  y\n"},
		{"ls d nope z e", "z\nd:\nx  y\nls: nope: No such file or directory\ne:\n"},
		{"ls nope d", "ls: nope: No such file or directory\nd:\nx  y\n"},
		{"ls -l a.asm b.asm", "-        1 a.asm\n-        2 b.asm\n"},
		{"ls a.asm -l d", "-        1 a.asm\nd:\n-        0 x\n-        0 y\n"},
		{"ls *.asm | cat", "a.asm\nb.asm\n"},
		{"ls a.asm d | cat", "a.asm\nd:\nx\ny\n"},
		{"ls a.asm " + long + " d", "a.asm\n" + long + "\nd:\nx  y\n"},
		{"ls d d d d d d", strings.Repeat("d:\nx  y\n", 6)},
	} {
		s.want(c.line, c.line+"\n"+c.want+"/$ ")
	}
}

func TestCatRefusesItsOwnOutput(t *testing.T) {
	s := newOS(t, map[string]string{"a": "1\n", "b": strings.Repeat("abcdefg\n", 1250), "bin/": ""})
	s.want("cat b a > a", "cat b a > a\n/$ ")
	if got, want := s.file("a"), s.file("b")+"cat: a: File is the output\n"; got != want {
		t.Fatalf("a has %d bytes, want %d", len(got), len(want))
	}
	s.want("cat a | rm b", "cat a | rm b\n/$ ")
}
