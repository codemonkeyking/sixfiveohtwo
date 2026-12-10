package firmware

import "embed"

//go:embed rom/kernal.asm rom/monitor.asm
var FS embed.FS

func Kernal() (string, error) {
	b, err := FS.ReadFile("rom/kernal.asm")
	if err != nil {
		return "", err
	}
	return string(b), nil
}

func Monitor() (string, error) {
	b, err := FS.ReadFile("rom/monitor.asm")
	if err != nil {
		return "", err
	}
	return string(b), nil
}
