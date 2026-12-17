package cc

import (
	"errors"
	"fmt"
	"path/filepath"
	"regexp"
	"strings"
)

// ErrOutsideRoot reports a source or #include outside Toolchain.Root.
var ErrOutsideRoot = errors.New("outside the mounted root")

const openedPrefix = "Opened include file '"

// report splits what cc65 -v printed on stdout into the files it opened for
// #include, as it named them, and ok, false when a line is not one cc65
// prints. An include name holding a newline leaves such a line, so it cannot
// hide part of itself from the check. asm is cc65's output file.
func report(stdout, asm string) (opened []string, ok bool) {
	ok = true
	for _, line := range strings.Split(stdout, "\n") {
		if name, found := strings.CutPrefix(line, openedPrefix); found && strings.HasSuffix(name, "'") {
			opened = append(opened, strings.TrimSuffix(name, "'"))
		} else if line != "" && !progress.MatchString(line) &&
			line != "Opened output file '"+asm+"'" &&
			line != "Wrote output to '"+asm+"'" &&
			line != "Closed output file '"+asm+"'" {
			ok = false
		}
	}
	return opened, ok
}

var progress = regexp.MustCompile(`^(\d+ errors, \d+ warnings|Running optimizer for (function '\w+'|global code segment))$`)

// allowed reports, as an error, whether the host file at path, after
// symlinks, lies outside both Root and the toolchain's headers. An empty
// Root allows every file. path must not be cleaned first: ".." after a
// symlink means what it means to the host.
func (t Toolchain) allowed(path string) error {
	if t.Root == "" {
		return nil
	}
	real, err := filepath.EvalSymlinks(path)
	if err == nil {
		real, err = filepath.Abs(real)
	}
	if err != nil {
		return ErrOutsideRoot
	}
	for _, dir := range []string{t.Root, t.target("include"), filepath.Join(t.Dir, "share", "cc65", "include")} {
		base, err := filepath.EvalSymlinks(dir)
		if err != nil {
			continue
		}
		if base, err = filepath.Abs(base); err != nil {
			continue
		}
		if r, err := filepath.Rel(base, real); err == nil && filepath.IsLocal(r) {
			return nil
		}
	}
	return ErrOutsideRoot
}

// inputs returns the path of every file named in opened, taking relative
// names from dir. It fails on the first one Root does not allow, before
// anything cc65 read after it can be reported.
func (t Toolchain) inputs(opened []string, dir string) ([]string, error) {
	var paths []string
	for _, name := range opened {
		p := name
		if !filepath.IsAbs(p) {
			p = dir + p // not Join, which would clean ".."
		}
		if err := t.allowed(p); err != nil {
			return nil, fmt.Errorf("#include %q is %w", name, err)
		}
		paths = append(paths, p)
	}
	return paths, nil
}
