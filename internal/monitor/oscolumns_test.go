package monitor_test

import (
	"bytes"
	"fmt"
	"strings"
	"testing"
)

// inDir makes a root whose directory d holds the names.
func inDir(names ...string) map[string]string {
	files := map[string]string{"d/": ""}
	for _, name := range names {
		files["d/"+name] = ""
	}
	return files
}

// numberedNames returns n names of equal length: prefix001, prefix002, ...
func numberedNames(prefix string, n int) []string {
	names := make([]string, n)
	for i := range names {
		names[i] = fmt.Sprintf("%s%03d", prefix, i+1)
	}
	return names
}

func TestLsPrintsColumns(t *testing.T) {
	name38 := strings.Repeat("a", 37)
	name26 := strings.Repeat("b", 25)
	for _, c := range []struct {
		name  string
		files map[string]string
		want  string
	}{
		{"three names on a row", inDir("a.txt", "bin/", "src/"), "a.txt  bin/   src/\n"},
		{"one name", inDir("a"), "a\n"},
		{"an empty directory", inDir(), ""},
		{"two names of 38 characters", inDir(name38+"1", name38+"2"), name38 + "1  " + name38 + "2\n"},
		{"a directory of 37 characters and its slash", inDir(name38+"/", "z"), name38 + "/  z\n"},
		{"three names of 26 characters", inDir(name26+"1", name26+"2", name26+"3"),
			name26 + "1  " + name26 + "3\n" + name26 + "2\n"},
	} {
		t.Run(c.name, func(t *testing.T) {
			newOS(t, c.files).want("ls d", "ls d\n"+c.want+"/$ ")
		})
	}
}

func TestLsRunsDownTheColumns(t *testing.T) {
	var names []string
	for i := 1; i <= 30; i++ {
		names = append(names, fmt.Sprintf("file%02d", i))
	}
	s := newOS(t, inDir(names...))
	var want strings.Builder
	for r := range 3 {
		var row []string
		for i := r; i < len(names); i += 3 {
			row = append(row, names[i])
		}
		want.WriteString(strings.Join(row, "  ") + "\n")
	}
	s.want("ls d", "ls d\n"+want.String()+"/$ ")
}

// The names wait in bank 1, so the program in main memory is not touched.
func TestLsKeepsMainMemory(t *testing.T) {
	s := newOS(t, inDir(numberedNames("n", 40)...))
	for a := 0x0a00; a < 0xbb00; a++ {
		s.m.CPU.Memory[a] = byte(a * 7)
	}
	before := bytes.Clone(s.m.CPU.Memory[0x0a00:0xbb00])
	if got := s.enter("ls d"); !strings.Contains(got, "n001  n00") {
		t.Fatalf("no columns: %q", got)
	}
	if !bytes.Equal(before, s.m.CPU.Memory[0x0a00:0xbb00]) {
		t.Fatal("ls changed main memory")
	}
}

func TestLsFallsBackToOneNameALine(t *testing.T) {
	long := strings.Repeat("m", 39)
	for _, c := range []struct {
		name  string
		names []string
	}{
		{"39 characters", []string{"a", long, "z"}},
		{"a directory of 38 characters and its slash", []string{"a", long[:38] + "/", "z"}},
		{"a directory of 255 characters", []string{"a", strings.Repeat("m", 255) + "/", "z"}},
		{"256 entries", numberedNames("f", 256)},
	} {
		t.Run(c.name, func(t *testing.T) {
			newOS(t, inDir(c.names...)).want("ls d", "ls d\n"+strings.Join(c.names, "\n")+"\n/$ ")
		})
	}
}

// 255 entries, the most that fit the slots: 13 columns of 20 rows.
func TestLsColumnsHold255Names(t *testing.T) {
	names := numberedNames("f", 255)
	got := newOS(t, inDir(names...)).enter("ls d")
	rows := strings.Split(strings.TrimSuffix(strings.TrimPrefix(got, "ls d\n"), "\n/$ "), "\n")
	if len(rows) != 20 {
		t.Fatalf("%d rows: %q", len(rows), got)
	}
	for r, row := range rows {
		var want []string
		for i := r; i < len(names); i += 20 {
			want = append(want, names[i])
		}
		if row != strings.Join(want, "  ") {
			t.Fatalf("row %d %q, want %q", r, row, want)
		}
	}
}

func TestLsOffTheScreenStaysOneNameALine(t *testing.T) {
	s := newOS(t, map[string]string{"d/a": "12345", "d/b": "", "d/bin/": ""})
	s.want("ls d > list.txt", "ls d > list.txt\n/$ ")
	if got := s.file("list.txt"); got != "a\nb\nbin/\n" {
		t.Fatalf("list.txt %q", got)
	}
	s.want("ls d | cat", "ls d | cat\na\nb\nbin/\n/$ ")
	s.want("ls -l d", "ls -l d\n-        5 a\n-        0 b\nd        - bin/\n/$ ")
	s.want("ls d/a", "ls d/a\nd/a\n/$ ")
}

func TestLsHidesDotFilesWithoutA(t *testing.T) {
	s := newOS(t, map[string]string{"d/.x": "1", "d/a": "22", "d/.git/": "", "d/b": "", "e/.only": ""})
	for _, c := range []struct{ line, want string }{
		{"ls d", "a  b\n"},
		{"ls -a d", ".git/  .x     a      b\n"},
		{"ls d -a", ".git/  .x     a      b\n"},
		{"ls -l d", "-        2 a\n-        0 b\n"},
		{"ls -la d", "d        - .git/\n-        1 .x\n-        2 a\n-        0 b\n"},
		{"ls -al d", "d        - .git/\n-        1 .x\n-        2 a\n-        0 b\n"},
		{"ls -a -l e", "-        0 .only\n"},
		{"ls d | cat", "a\nb\n"},
		{"ls -a d | cat", ".git/\n.x\na\nb\n"},
		{"ls e", ""},
		{"ls d/.x", "d/.x\n"}, // named, so not hidden
		{"ls d e", "d:\na  b\ne:\n"},
		{"ls -a e d/a", "d/a\ne:\n.only\n"},
	} {
		s.want(c.line, c.line+"\n"+c.want+"/$ ")
	}
	// The next ls hides them again, and wildcards still find them.
	s.want("ls d", "ls d\na  b\n/$ ")
	s.want("ls d/.x*", "ls d/.x*\nd/.x\n/$ ")
}

// A hidden name neither widens the columns nor makes ls give them up.
func TestLsHiddenNamesDoNotCountForColumns(t *testing.T) {
	newOS(t, inDir("a", "b", "."+strings.Repeat("h", 60))).want("ls d", "ls d\na  b\n/$ ")
}
