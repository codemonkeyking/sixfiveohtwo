// Package cc compiles C source into go65 load images with a cc65 toolchain
// on the host (ADR 0071). The toolchain directory holds cc65's bin/ and
// share/cc65/, plus go65/ with the go65 target's go65.lib, go65.cfg, and
// include/go65.h that `make clib` installs.
package cc

import (
	"bytes"
	"errors"
	"fmt"
	"os"
	"os/exec"
	"path/filepath"
	"strings"
)

// ErrNotFound reports a toolchain directory without cc65 or the go65 target.
var ErrNotFound = errors.New("cc65 not found")

// Toolchain is a cc65 install with the go65 target.
type Toolchain struct {
	Dir string
}

func (t Toolchain) bin(name string) string {
	return filepath.Join(t.Dir, "bin", name)
}

func (t Toolchain) target(name string) string {
	return filepath.Join(t.Dir, "go65", name)
}

// Check reports ErrNotFound, with the directory, when cc65 or the go65
// target is missing.
func (t Toolchain) Check() error {
	for _, p := range []string{t.bin("cc65"), t.bin("ca65"), t.bin("ld65"), t.target("go65.lib"), t.target("go65.cfg")} {
		if _, err := os.Stat(p); err != nil {
			return fmt.Errorf("%w: %s", ErrNotFound, t.Dir)
		}
	}
	return nil
}

// Compile compiles the C file at the host path src for the go65 target and
// returns the load image: two bytes of load address, then the program.
// Build files go to a temporary directory, never beside src. #include
// "..." resolves from src's directory. A compile or link error returns the
// first error line the tools printed.
func (t Toolchain) Compile(src string) ([]byte, error) {
	image, _, err := t.compile(src, false)
	return image, err
}

// compile is Compile, and with deps also returns the files the build read
// (the source and its #include "..." files) as absolute paths.
func (t Toolchain) compile(src string, deps bool) ([]byte, []string, error) {
	if err := t.Check(); err != nil {
		return nil, nil, err
	}
	tmp, err := os.MkdirTemp("", "go65-cc-")
	if err != nil {
		return nil, nil, err
	}
	defer func() { _ = os.RemoveAll(tmp) }()
	dir, name := filepath.Split(src)
	asm := filepath.Join(tmp, "prog.s")
	obj := filepath.Join(tmp, "prog.o")
	out := filepath.Join(tmp, "prog.bin")
	depFile := filepath.Join(tmp, "prog.dep")
	compile := []string{t.bin("cc65"), "-t", "none", "-O", "-I", t.target("include"), "-o", asm, name}
	if deps {
		compile = append(compile, "--create-dep", depFile)
	}
	steps := [][]string{
		compile,
		{t.bin("ca65"), "-t", "none", "-o", obj, asm},
		{t.bin("ld65"), "-C", t.target("go65.cfg"), "-o", out, obj, t.target("go65.lib")},
	}
	for _, step := range steps {
		if err := t.run(dir, step); err != nil {
			return nil, nil, err
		}
	}
	image, err := os.ReadFile(out)
	if err != nil || !deps {
		return image, nil, err
	}
	text, err := os.ReadFile(depFile)
	if err != nil {
		return nil, nil, err
	}
	return image, parseDeps(string(text), dir), nil
}

func (t Toolchain) run(dir string, args []string) error {
	cmd := exec.Command(args[0], args[1:]...)
	if dir != "" {
		cmd.Dir = dir
	}
	cmd.Env = append(os.Environ(), "CC65_HOME="+filepath.Join(t.Dir, "share", "cc65"))
	var msg bytes.Buffer
	cmd.Stdout = &msg
	cmd.Stderr = &msg
	if err := cmd.Run(); err != nil {
		if line := firstError(msg.String()); line != "" {
			return errors.New(line)
		}
		return fmt.Errorf("%s: %w", filepath.Base(args[0]), err)
	}
	return nil
}

// firstError picks the line that says which memory area overflowed, else
// the first line that names an error, else the first non-empty line.
func firstError(text string) string {
	first := ""
	for _, line := range strings.Split(text, "\n") {
		line = strings.TrimSpace(line)
		if strings.Contains(line, "overflows memory area") {
			return line
		}
	}
	for _, line := range strings.Split(text, "\n") {
		line = strings.TrimSpace(line)
		if line == "" {
			continue
		}
		if strings.Contains(line, "Error") {
			return line
		}
		if first == "" {
			first = line
		}
	}
	return first
}
