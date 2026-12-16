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
		{"go code", []string{"internal/cpu/cpu.go"}, "test lint bdd"},
		{"go test file", []string{"internal/cpu/edge_test.go", "docs/a.md"}, "test lint bdd"},
		{"module file", []string{"go.sum"}, "test lint bdd"},
		{"build file", []string{"Makefile"}, "test lint bdd"},
		{"6502 source", []string{"rom/kernal.asm"}, "test bdd"},
		{"example and docs", []string{"examples/hello.asm", "docs/a.md"}, "test bdd"},
		{"feature", []string{"features/os-shell.feature"}, "test bdd"},
		{"unknown file", []string{"notes.txt"}, "test lint bdd"},
		{"workflow", []string{".github/workflows/pull-request-checks.yml"}, "test lint bdd"},
		{"the gates themselves", []string{"scripts/gates.sh"}, "test lint bdd"},
		{"workflow plus docs", []string{".github/workflows/pull-request-checks.yml", "docs/a.md"}, "test lint bdd"},
		{"the gates test", []string{"scripts/gates_test.go"}, "test lint bdd"},
		{"the hook", []string{".husky/pre-commit"}, "test lint bdd"},
		{"docs plus an unknown file", []string{"docs/a.md", "notes.txt"}, "test lint bdd"},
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
	if err != nil || strings.TrimSpace(string(out)) != "test lint bdd" {
		t.Fatalf("%q %v", out, err)
	}
}
