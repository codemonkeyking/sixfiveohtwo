package features_test

import (
	"fmt"
	"os"
	"path/filepath"
	"regexp"
	"sort"
	"strings"
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
)

// c-testsuite (github.com/c-testsuite/c-testsuite) is fetched by
// `make c-testsuite-fetch` and is not committed (ADR 0092). Each C89 test is
// preprocessed with cpp, compiled with mcc, run in the OS shell, and its output compared with the
// test's .expected file. c-testsuite.skip lists the tests that do not pass
// yet, with a reason; a test that passes and is listed fails the run, so the
// list stays true.
const (
	cTestSuiteTests = "testdata/c-testsuite/tests/single-exec"
	cTestSuiteSkip  = "c-testsuite.skip"
	// cTestCycles is how long mcc or a test program may run before it is
	// stopped as hung.
	cTestCycles = 5_000_000_000
)

// cycleBreaker stops a shell program that has run for too long.
type cycleBreaker struct {
	c     *cpu.CPU
	start uint64
}

func (b *cycleBreaker) Start(cycles uint64) { b.start = cycles }
func (b *cycleBreaker) Sync(uint64)         {}
func (b *cycleBreaker) Break() bool         { return b.c.Cycles-b.start > cTestCycles }
func (b *cycleBreaker) Done()               {}

// parseSkips reads lines of "NNNNN reason"; blank lines and # comments are
// ignored. A line without a reason is an error.
func parseSkips(text string) (map[string]string, error) {
	skips := map[string]string{}
	for i, line := range strings.Split(text, "\n") {
		line = strings.TrimSpace(line)
		if line == "" || strings.HasPrefix(line, "#") {
			continue
		}
		id, reason, ok := strings.Cut(line, " ")
		reason = strings.TrimSpace(reason)
		if !ok || reason == "" {
			return nil, fmt.Errorf("skip list line %d: %q needs a test and a reason", i+1, line)
		}
		if _, dup := skips[id]; dup {
			return nil, fmt.Errorf("skip list line %d: %s is listed twice", i+1, id)
		}
		skips[id] = reason
	}
	return skips, nil
}

// c89Tests returns the names (without .c) of the tests tagged c89, sorted.
func c89Tests(dir string) ([]string, error) {
	tags, err := filepath.Glob(filepath.Join(dir, "*.c.tags"))
	if err != nil {
		return nil, err
	}
	var names []string
	for _, f := range tags {
		body, err := os.ReadFile(f)
		if err != nil {
			return nil, err
		}
		for _, tag := range strings.Fields(string(body)) {
			if tag == "c89" {
				names = append(names, strings.TrimSuffix(filepath.Base(f), ".c.tags"))
			}
		}
	}
	sort.Strings(names)
	return names, nil
}

var promptTail = regexp.MustCompile(`(?s)/\$ $`)

// programOutput is what a command printed: the echoed command line and the
// closing prompt are dropped, and line ends are normalized.
func programOutput(shell, command string) string {
	out := strings.ReplaceAll(shell, "\r", "")
	out = strings.TrimPrefix(out, command+"\n")
	out = promptTail.ReplaceAllString(out, "")
	return strings.TrimRight(out, " \n")
}

// sameOutput compares output with the expected file, ignoring trailing blanks.
func sameOutput(got, want string) bool {
	return strings.TrimRight(got, " \n") == strings.TrimRight(strings.ReplaceAll(want, "\r", ""), " \n")
}

// runCTest compiles and runs one test in a fresh machine and reports why it
// did not pass, or "" when it did.
func runCTest(name, dir string) (string, error) {
	w := &world{}
	defer w.leaveWorkspace()
	if err := w.reset(); err != nil {
		return "", err
	}
	w.hooks = &cycleBreaker{c: w.machine.CPU}
	if err := w.workspace(); err != nil {
		return "", err
	}
	if err := w.mountRoot(); err != nil {
		return "", err
	}
	if err := w.miniC(); err != nil {
		return "", err
	}
	src, err := os.ReadFile(filepath.Join(w.prevDir, dir, name+".c"))
	if err != nil {
		return "", err
	}
	want, err := os.ReadFile(filepath.Join(w.prevDir, dir, name+".c.expected"))
	if err != nil {
		return "", err
	}
	if err := os.WriteFile(filepath.Join(w.fileDir, "t.c"), src, 0o644); err != nil {
		return "", err
	}
	if err := w.shellCommand("cpp t.c > t.i"); err != nil {
		return "", err
	}
	if msg := programOutput(w.out.String()[w.mark:], "cpp t.c > t.i"); msg != "" {
		return "cpp: " + firstLine(msg), nil
	}
	if err := w.shellCommand("mcc t.i"); err != nil {
		return "", err
	}
	if _, err := os.Stat(filepath.Join(w.fileDir, "t.asm")); err != nil {
		return "mcc: " + firstLine(programOutput(w.out.String()[w.mark:], "mcc t.i")), nil
	}
	if err := w.shellCommand("./t.asm"); err != nil {
		return "", err
	}
	got := programOutput(w.out.String()[w.mark:], "./t.asm")
	if !sameOutput(got, string(want)) {
		return "output differs: " + firstLine(got), nil
	}
	return "", nil
}

func firstLine(s string) string {
	line, _, _ := strings.Cut(s, "\n")
	if len(line) > 70 {
		line = line[:70]
	}
	return line
}

func TestCTestSuite(t *testing.T) {
	names, err := c89Tests(cTestSuiteTests)
	if err != nil || len(names) == 0 {
		if os.Getenv("C_TESTSUITE_REQUIRED") != "" {
			t.Fatalf("c-testsuite is not fetched (%v)", err)
		}
		t.Skip("c-testsuite is not fetched (run make c-testsuite-fetch)")
	}
	body, err := os.ReadFile(cTestSuiteSkip)
	if err != nil {
		t.Fatal(err)
	}
	skips, err := parseSkips(string(body))
	if err != nil {
		t.Fatal(err)
	}
	passed, skipped, failed := 0, 0, 0
	for _, name := range names {
		why, err := runCTest(name, cTestSuiteTests)
		if err != nil {
			t.Fatalf("%s: %v", name, err)
		}
		reason, listed := skips[name]
		switch {
		case why == "" && listed:
			failed++
			t.Errorf("%s passes now; remove it from %s (%s)", name, cTestSuiteSkip, reason)
		case why == "":
			passed++
		case listed:
			skipped++
		default:
			failed++
			t.Errorf("%s: %s", name, why)
		}
	}
	for id := range skips {
		if sort.SearchStrings(names, id) == len(names) || names[sort.SearchStrings(names, id)] != id {
			t.Errorf("%s is in %s but is not a c89 test", id, cTestSuiteSkip)
			failed++
		}
	}
	t.Logf("c-testsuite: %d passed, %d skipped, %d failed", passed, skipped, failed)
}

func TestParseSkips(t *testing.T) {
	got, err := parseSkips("# a comment\n\n00033 && skips a call\n00168  32-bit int\n")
	if err != nil || len(got) != 2 || got["00033"] != "&& skips a call" || got["00168"] != "32-bit int" {
		t.Fatalf("got %v, %v", got, err)
	}
	for _, bad := range []string{"00033\n", "00033 \n", "00001 a\n00001 b\n"} {
		if _, err := parseSkips(bad); err == nil {
			t.Errorf("%q should be refused", bad)
		}
	}
}

func TestProgramOutputAndCompare(t *testing.T) {
	if got := programOutput("./t.asm\r\nhello\r\n/$ ", "./t.asm"); got != "hello" {
		t.Fatalf("got %q", got)
	}
	if got := programOutput("./t.asm\n/$ ", "./t.asm"); got != "" {
		t.Fatalf("got %q", got)
	}
	if !sameOutput("a\nb", "a\r\nb\n\n") || sameOutput("a", "b") {
		t.Fatal("sameOutput")
	}
}

func TestC89Tests(t *testing.T) {
	dir := t.TempDir()
	for name, tags := range map[string]string{"00002": "portable\nc89\n", "00001": "c89\n", "00003": "c99\n"} {
		if err := os.WriteFile(filepath.Join(dir, name+".c.tags"), []byte(tags), 0o644); err != nil {
			t.Fatal(err)
		}
	}
	got, err := c89Tests(dir)
	if err != nil || strings.Join(got, ",") != "00001,00002" {
		t.Fatalf("got %v, %v", got, err)
	}
}
