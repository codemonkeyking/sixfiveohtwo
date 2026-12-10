//go:build !(darwin || linux || freebsd || netbsd || openbsd)

package tty

import "os"

func makeRawFile(file *os.File) func() {
	return func() {}
}
