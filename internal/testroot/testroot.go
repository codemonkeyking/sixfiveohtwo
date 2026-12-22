// Package testroot puts the shell into a root a test mounts. The shell is a
// /bin program (ADR 0110), so every test that boots the OS needs one.
package testroot

import (
	"os"
	"path/filepath"
	"runtime"
	"strings"
	"testing"
)

// repo is the repository root, found from this file.
func repo() string {
	_, file, _, _ := runtime.Caller(0)
	return filepath.Join(filepath.Dir(file), "..", "..")
}

// Shell returns the source of examples/bin/sh.asm with its include of
// include/os.asm written out, so it assembles in any root.
func Shell() (string, error) {
	sh, err := os.ReadFile(filepath.Join(repo(), "examples", "bin", "sh.asm"))
	if err != nil {
		return "", err
	}
	inc, err := os.ReadFile(filepath.Join(repo(), "include", "os.asm"))
	if err != nil {
		return "", err
	}
	return strings.Replace(string(sh), `.include "../../include/os.asm"`, string(inc), 1), nil
}

// Write puts the shell in dir/bin/sh.asm unless something is already there.
func Write(dir string) error {
	p := filepath.Join(dir, "bin", "sh.asm")
	if _, err := os.Stat(p); err == nil {
		return nil
	}
	src, err := Shell()
	if err != nil {
		return err
	}
	if err := os.MkdirAll(filepath.Dir(p), 0o755); err != nil {
		return err
	}
	return os.WriteFile(p, []byte(src), 0o644)
}

// Install is Write that fails the test.
func Install(t testing.TB, dir string) {
	t.Helper()
	if err := Write(dir); err != nil {
		t.Fatal(err)
	}
}
