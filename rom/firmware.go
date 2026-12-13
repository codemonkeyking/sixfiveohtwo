package rom

import "embed"

//go:embed kernal.asm monitor.asm shell.asm monext.asm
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

// Shell is the OS shell image at $DA00 with its syscall table (ADR 0065).
func Shell() (string, error) {
	b, err := FS.ReadFile("shell.asm")
	if err != nil {
		return "", err
	}
	return string(b), nil
}

// MonExt is the monitor extension image at $D100 (ADR 0063, 0064).
func MonExt() (string, error) {
	b, err := FS.ReadFile("monext.asm")
	if err != nil {
		return "", err
	}
	return string(b), nil
}
