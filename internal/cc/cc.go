// Package cc compiles C source into go65 load images with a cc65 toolchain
// on the host (ADR 0071). The toolchain directory holds cc65's bin/ and
// share/cc65/, plus go65/ with the go65 target's go65.lib, go65.cfg, and
// include/go65.h and go65sys.h that `make clib` installs.
package cc

import (
	"bytes"
	"errors"
	"fmt"
	"os"
	"os/exec"
	"path/filepath"
	"slices"
	"strings"
)

// ErrNotFound reports a toolchain directory without cc65 or the go65 target.
var ErrNotFound = errors.New("cc65 not found")

// Toolchain is a cc65 install with the go65 target.
type Toolchain struct {
	Dir string
	// Root, when set, is the only directory besides the toolchain's headers
	// that the source and its #include files may come from.
	Root string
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
// first error line the tools printed. A source or #include outside Root
// returns ErrOutsideRoot, and nothing else from the build.
func (t Toolchain) Compile(src string) ([]byte, error) {
	image, _, err := t.compile(src)
	return image, err
}

// compile is Compile, and also returns the files the build read (the source
// and every #include file) as paths.
func (t Toolchain) compile(src string) ([]byte, []string, error) {
	if err := t.Check(); err != nil {
		return nil, nil, err
	}
	if err := t.allowed(src); err != nil {
		return nil, nil, fmt.Errorf("source is %w", err)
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
	// cc65 reads #include files itself; -v makes it name each one, also
	// when the compile then fails.
	stdout, stderr, err := t.run(dir, []string{t.bin("cc65"), "-v", "-t", "none", "-O", "-I", t.target("include"), "-o", asm, name})
	opened, complete := report(stdout, asm)
	deps, outside := t.inputs(opened, dir)
	if outside != nil {
		return nil, nil, outside
	}
	if !complete && t.Root != "" {
		return nil, nil, fmt.Errorf("an #include is %w", ErrOutsideRoot)
	}
	if err != nil {
		return nil, nil, toolError("cc65", stderr, err)
	}
	for _, step := range [][]string{
		{t.bin("ca65"), "-t", "none", "-o", obj, asm},
		{t.bin("ld65"), "-C", t.target("go65.cfg"), "-o", out, obj, t.target("go65.lib")},
	} {
		if stdout, stderr, err := t.run(dir, step); err != nil {
			return nil, nil, toolError(filepath.Base(step[0]), stderr+stdout, err)
		}
	}
	image, err := os.ReadFile(out)
	if err != nil {
		return nil, nil, err
	}
	return image, append([]string{src}, deps...), nil
}

func (t Toolchain) run(dir string, args []string) (string, string, error) {
	cmd := exec.Command(args[0], args[1:]...)
	if dir != "" {
		cmd.Dir = dir
	}
	// CC65_INC would add header directories of the caller's choosing.
	cmd.Env = append(slices.DeleteFunc(os.Environ(), func(v string) bool { return strings.HasPrefix(v, "CC65_INC=") }),
		"CC65_HOME="+filepath.Join(t.Dir, "share", "cc65"))
	var stdout, stderr bytes.Buffer
	cmd.Stdout = &stdout
	cmd.Stderr = &stderr
	err := cmd.Run()
	return stdout.String(), stderr.String(), err
}

// toolError is the tool's first error line, or its exit status.
func toolError(tool, text string, err error) error {
	if line := firstError(text); line != "" {
		return errors.New(line)
	}
	return fmt.Errorf("%s: %w", tool, err)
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
