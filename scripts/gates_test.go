package scripts_test

import (
	"os/exec"
	"strings"
	"testing"
)

func classify(t *testing.T, files ...string) string {
	t.Helper()
	cmd := exec.Command("sh", "gates.sh", "--classify")
	cmd.Stdin = strings.NewReader(strings.Join(files, "\n") + "\n")
	out, err := cmd.Output()
	if err != nil {
		t.Fatal(err)
	}
	return strings.TrimSpace(string(out))
}

func TestGateSelection(t *testing.T) {
	for _, tc := range []struct {
		name  string
		files []string
		want  string
	}{
		{"docs only", []string{"docs/backlog.md", "openspec/specs/brk/spec.md", "README.md", "AGENTS.md"}, ""},
		{"agent files only", []string{".agents/skills/x.md", ".claude/skills/y.md"}, ""},
		{"go code", []string{"internal/other/other.go"}, "test lint bdd"},
		{"ported program", []string{"cmd/go65/main_test.go", "docs/a.md"}, "test lint bdd rust"},
		{"ported recorder", []string{"internal/movie/movie.go"}, "test lint bdd rust"},
		{"ported go package", []string{"internal/cpu/cpu.go"}, "test lint bdd rust"},
		{"ported go family", []string{"internal/cpu/math/math.go"}, "test lint bdd rust"},
		{"go trace", []string{"internal/parity/cputrace/main.go"}, "test lint bdd rust"},
		{"ported assembler", []string{"internal/assemble/assemble.go"}, "test lint bdd rust"},
		{"ported display", []string{"internal/display/image.go"}, "test lint bdd rust"},
		{"ported sound", []string{"internal/sound/voice.go", "internal/soundtest/ear.go"}, "test lint bdd rust"},
		{"sound test file", []string{"internal/sound/testdata/mono44100.mp3"}, "test lint bdd rust"},
		{"ported computer", []string{"internal/computer/mm.go", "internal/keyboard/keyboard.go"}, "test lint bdd rust"},
		{"ported session", []string{"internal/monitor/monitor.go", "internal/osfs/osfs.go", "internal/tty/raw.go"}, "test lint bdd rust"},
		{"ported C", []string{"internal/cc/testdata/calls.c", "internal/testroot/testroot.go"}, "test lint bdd rust"},
		{"rom package", []string{"rom/rom.go"}, "test lint bdd rust"},
		{"the speaker", []string{"internal/sound/speaker/speaker.go"}, "test lint bdd rust"},
		{"go decoder", []string{"third_party/go-mp3/decode.go"}, "test lint bdd rust"},
		{"the window", []string{"internal/display/window/window.go"}, "test lint bdd rust"},
		{"rust code", []string{"crates/cpu/src/lib.rs"}, "rust"},
		{"rust manifests", []string{"Cargo.toml", "Cargo.lock", "docs/a.md"}, "rust"},
		{"rust and 6502", []string{"crates/cpu/src/lib.rs", "rom/kernal.asm"}, "test bdd rust"},
		{"module file", []string{"go.sum"}, "test lint bdd"},
		{"build file", []string{"Makefile"}, "test lint bdd rust"},
		{"tool pins", []string{"mise.toml"}, "test lint bdd rust"},
		{"6502 source", []string{"rom/kernal.asm"}, "test bdd rust"},
		{"example and docs", []string{"examples/hello.asm", "docs/a.md"}, "test bdd rust"},
		{"feature", []string{"features/os-shell.feature"}, "test bdd rust"},
		{"skip list", []string{"features/c-testsuite.skip"}, "test bdd rust"},
		{"tools", []string{"tools/x"}, "test bdd rust"},
		{"unknown file", []string{"notes.txt"}, "test lint bdd rust"},
		{"workflow", []string{".github/workflows/pull-request-checks.yml"}, "test lint bdd rust"},
		{"the gates themselves", []string{"scripts/gates.sh"}, "test lint bdd rust"},
		{"workflow plus docs", []string{".github/workflows/pull-request-checks.yml", "docs/a.md"}, "test lint bdd rust"},
		{"the gates test", []string{"scripts/gates_test.go"}, "test lint bdd rust"},
		{"the hook", []string{".husky/pre-commit"}, "test lint bdd rust"},
		{"docs plus an unknown file", []string{"docs/a.md", "notes.txt"}, "test lint bdd rust"},
	} {
		if got := classify(t, tc.files...); got != tc.want {
			t.Errorf("%s: %q, want %q", tc.name, got, tc.want)
		}
	}
}

func TestEmptyChangeListRunsEverything(t *testing.T) {
	cmd := exec.Command("sh", "gates.sh", "--classify")
	cmd.Stdin = strings.NewReader("")
	out, err := cmd.Output()
	if err != nil || strings.TrimSpace(string(out)) != "test lint bdd rust" {
		t.Fatalf("%q %v", out, err)
	}
}
