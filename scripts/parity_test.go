package scripts_test

import (
	"fmt"
	"os"
	"os/exec"
	"path/filepath"
	"strings"
	"testing"
)

// stand writes a program that stands in for a cputrace: it prints digests,
// or cases when asked for a block, and exits with status.
func stand(t *testing.T, digests, cases string, status int) string {
	t.Helper()
	path := filepath.Join(t.TempDir(), "trace")
	script := fmt.Sprintf("#!/bin/sh\ncase \"$*\" in\n*-block*) cat <<'E'\n%sE\n;;\n*) cat <<'E'\n%sE\nesac\nexit %d\n", cases, digests, status)
	if err := os.WriteFile(path, []byte(script), 0o755); err != nil {
		t.Fatal(err)
	}
	return path
}

func parity(t *testing.T, args ...string) (string, bool) {
	t.Helper()
	cmd := exec.Command("sh", append([]string{"parity.sh"}, args...)...)
	cmd.Env = append(os.Environ(), "PARITY_WORK="+t.TempDir())
	out, err := cmd.CombinedOutput()
	return string(out), err == nil
}

const whole = "op 00: 11\nop 01: 22\nend: 2 blocks\n"

func TestParityAgrees(t *testing.T) {
	out, ok := parity(t, stand(t, whole, "", 0), stand(t, whole, "", 0), "-rom", "x")
	if !ok || !strings.Contains(out, "agree (2 blocks)") {
		t.Fatalf("ok=%v %s", ok, out)
	}
}

func TestParityNamesTheFirstCase(t *testing.T) {
	out, ok := parity(t,
		stand(t, whole, "0: A=00\n1: A=01\n2: A=02\n", 0),
		stand(t, "op 00: 11\nop 01: 33\nend: 2 blocks\n", "0: A=00\n1: A=99\n2: A=98\n", 0))
	if ok {
		t.Fatalf("passed: %s", out)
	}
	for _, want := range []string{"block 'op 01'", "Go:   1: A=01", "Rust: 1: A=99"} {
		if !strings.Contains(out, want) {
			t.Errorf("no %q in: %s", want, out)
		}
	}
	if strings.Contains(out, "A=98") {
		t.Errorf("more than the first case: %s", out)
	}
}

func TestParityFailsWhenATraceEndsEarly(t *testing.T) {
	short := "op 00: 11\n"
	for name, pair := range map[string][2]string{
		"Go":   {short, whole},
		"Rust": {whole, short},
		"both": {short, short},
		"none": {"", ""},
	} {
		if out, ok := parity(t, stand(t, pair[0], "", 0), stand(t, pair[1], "", 0)); ok {
			t.Errorf("%s ends early: passed: %s", name, out)
		}
	}
}

func TestParityFailsWhenATraceDoes(t *testing.T) {
	good, bad := stand(t, whole, "", 0), stand(t, whole, "", 3)
	for _, pair := range [][2]string{{good, bad}, {bad, good}, {good, "/no/such/program"}} {
		if out, ok := parity(t, pair[0], pair[1]); ok || !strings.Contains(out, "a trace failed") {
			t.Errorf("ok=%v %s", ok, out)
		}
	}
}
