package rom

import "embed"

//go:embed kernal.asm monitor.asm editor.asm monext.asm
var FS embed.FS

func Kernal() (string, error) {
	b, err := FS.ReadFile("kernal.asm")
	if err != nil {
		return "", err
	}
	return string(b), nil
}

func Monitor() (string, error) {
	b, err := FS.ReadFile("monitor.asm")
	if err != nil {
		return "", err
	}
	return string(b), nil
}

func Editor() (string, error) {
	b, err := FS.ReadFile("editor.asm")
	if err != nil {
		return "", err
	}
	return string(b), nil
}

// MonExt is the monitor extension image at $D000 (ADR 0063).
func MonExt() (string, error) {
	b, err := FS.ReadFile("monext.asm")
	if err != nil {
		return "", err
	}
	return string(b), nil
}
