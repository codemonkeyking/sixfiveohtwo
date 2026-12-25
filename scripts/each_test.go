package scripts

import (
	"os"
	"os/exec"
	"path/filepath"
	"strings"
	"testing"
)

// each-test.sh stands between cargo and a test binary. This one has two
// tests, one that is ignored, and those in MORE. It lists them as a Rust one
// does.
const fakeBinary = `#!/bin/sh
case " $* " in *" --ignored "*) echo "slow: test"; exit ;; esac
for arg; do
  [ "$arg" = --list ] && printf 'good: test\nslow: test\nmod::fine: test\n%s' "$MORE" && exit
done
[ "$2" = --exact ] || exit 9
echo "ran $1" >>"$RAN"
[ "$1" != bad ] || { echo "bad failed because"; exit 101; }
`

func runEach(t *testing.T, more string) (string, string, error) {
	t.Helper()
	dir := t.TempDir()
	binary, ran := filepath.Join(dir, "binary"), filepath.Join(dir, "ran")
	if err := os.WriteFile(binary, []byte(fakeBinary), 0o755); err != nil {
		t.Fatal(err)
	}
	cmd := exec.Command("sh", "each-test.sh", binary, "--quiet")
	cmd.Env = append(os.Environ(), "RAN="+ran, "MORE="+more)
	out, err := cmd.CombinedOutput()
	log, _ := os.ReadFile(ran)
	return string(out), string(log), err
}

func TestEachTestRunsAlone(t *testing.T) {
	out, ran, err := runEach(t, "")
	if err != nil || strings.Count(ran, "ran ") != 2 || !strings.Contains(ran, "ran mod::fine\n") {
		t.Fatalf("%v, ran %q\n%s", err, ran, out)
	}
	if !strings.Contains(out, "2 tests passed") {
		t.Fatalf("%q", out)
	}
}

func TestEachTestShowsAFailure(t *testing.T) {
	out, ran, err := runEach(t, "bad: test\n")
	if err == nil || strings.Count(ran, "ran ") != 3 || !strings.Contains(out, "bad failed because") {
		t.Fatalf("%v, ran %q\n%s", err, ran, out)
	}
}
