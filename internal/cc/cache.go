package cc

import (
	"crypto/sha256"
	"encoding/hex"
	"fmt"
	"os"
	"path/filepath"
	"strings"
	"time"
)

// CompileCached is Compile with a cache (ADR 0078). The image is kept in
// cacheDir, outside the mounted root, under a name taken from src's
// absolute path, with the list of files the build read. A later call loads
// it unless the source, a file it read, or a toolchain file is newer than
// the image. A failed compile saves nothing and drops the old entry; a
// cache that cannot be written is ignored. An empty cacheDir compiles
// every time.
func (t Toolchain) CompileCached(src, cacheDir string) ([]byte, error) {
	abs, err := filepath.Abs(src)
	if err != nil || cacheDir == "" {
		return t.Compile(src)
	}
	sum := sha256.Sum256([]byte(abs))
	base := filepath.Join(cacheDir, hex.EncodeToString(sum[:]))
	if image, ok := t.cached(abs, base); ok {
		return image, nil
	}
	id := sourceID(abs) // taken before the compile, so an edit during it is seen
	image, deps, err := t.compile(abs, true)
	if err != nil {
		_ = os.Remove(base + ".img")
		_ = os.Remove(base + ".dep")
		return nil, err
	}
	save(cacheDir, base, image, deps, id)
	return image, nil
}

// cached returns the saved image when it exists and is fresh.
func (t Toolchain) cached(src, base string) ([]byte, bool) {
	info, err := os.Stat(base + ".img")
	if err != nil {
		return nil, false
	}
	list, err := os.ReadFile(base + ".dep")
	if err != nil {
		return nil, false
	}
	head, rest, _ := strings.Cut(string(list), "\n")
	if id := sourceID(src); id == "" || head != "source "+id {
		return nil, false
	}
	inputs := append([]string{src}, strings.Split(strings.TrimSpace(rest), "\n")...)
	for _, name := range []string{"cc65", "ca65", "ld65"} {
		inputs = append(inputs, t.bin(name))
	}
	for _, name := range []string{"go65.lib", "go65.cfg", filepath.Join("include", "go65.h")} {
		inputs = append(inputs, t.target(name))
	}
	for _, p := range inputs {
		if p != "" && newer(p, info.ModTime()) {
			return nil, false
		}
	}
	image, err := os.ReadFile(base + ".img")
	return image, err == nil
}

// newer reports whether p was modified after t, or cannot be read.
func newer(p string, t time.Time) bool {
	info, err := os.Stat(p)
	return err != nil || info.ModTime().After(t)
}

// sourceID names one state of the source file: its modification time and
// size. The entry is fresh only for exactly that state, so a source restored
// to an older time (git checkout, cp -p) is not mistaken for the cached one.
// It is empty when the file cannot be read.
func sourceID(src string) string {
	info, err := os.Stat(src)
	if err != nil {
		return ""
	}
	return fmt.Sprintf("%d %d", info.ModTime().UnixNano(), info.Size())
}

// save writes the dependency list and then the image, each through a
// temporary file and a rename, so no partial entry is ever read. Any error
// leaves the cache without an entry.
func save(dir, base string, image []byte, deps []string, id string) {
	if err := os.MkdirAll(dir, 0o755); err != nil {
		return
	}
	if writeAtomic(dir, base+".dep", []byte("source "+id+"\n"+strings.Join(deps, "\n")+"\n")) != nil ||
		writeAtomic(dir, base+".img", image) != nil {
		_ = os.Remove(base + ".img")
	}
}

func writeAtomic(dir, name string, body []byte) error {
	f, err := os.CreateTemp(dir, "tmp-*")
	if err != nil {
		return err
	}
	_, err = f.Write(body)
	if cerr := f.Close(); err == nil {
		err = cerr
	}
	if err == nil {
		err = os.Rename(f.Name(), name)
	}
	if err != nil {
		_ = os.Remove(f.Name())
	}
	return err
}

// parseDeps reads the first make rule ("target: a b \<newline> c") and returns its
// prerequisites as absolute paths, relative ones taken from dir.
func parseDeps(text, dir string) []string {
	text = strings.ReplaceAll(text, "\\\n", " ")
	text, _, _ = strings.Cut(text, "\n") // the rule; a phony rule follows
	if _, rest, ok := strings.Cut(text, ":"); ok {
		text = rest
	}
	var deps []string
	for _, p := range splitDeps(text) {
		if !filepath.IsAbs(p) {
			p = filepath.Join(dir, p)
		}
		deps = append(deps, p)
	}
	return deps
}

// splitDeps splits a make prerequisite list on spaces; a backslash before a
// space keeps it inside the name.
func splitDeps(text string) []string {
	var out []string
	var cur strings.Builder
	flush := func() {
		if cur.Len() > 0 {
			out = append(out, cur.String())
			cur.Reset()
		}
	}
	for i := 0; i < len(text); i++ {
		switch c := text[i]; {
		case c == '\\' && i+1 < len(text) && text[i+1] == ' ':
			cur.WriteByte(' ')
			i++
		case c == ' ' || c == '\t' || c == '\n' || c == '\r':
			flush()
		default:
			cur.WriteByte(c)
		}
	}
	flush()
	return out
}
