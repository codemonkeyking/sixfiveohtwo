//go:build darwin || linux || freebsd || netbsd || openbsd

package tty

import (
	"os"
	"syscall"
	"unsafe"
)

func makeRawFile(file *os.File) func() {
	fd := int(file.Fd())
	old, err := getTermios(fd)
	if err != nil {
		return func() {}
	}
	raw := old
	raw.Iflag &^= syscall.BRKINT | syscall.ICRNL | syscall.ISTRIP | syscall.IXON
	raw.Lflag &^= syscall.ECHO | syscall.ICANON | syscall.IEXTEN | syscall.ISIG
	raw.Cc[syscall.VMIN] = 1
	raw.Cc[syscall.VTIME] = 0
	if err := setTermios(fd, &raw); err != nil {
		return func() {}
	}
	return func() {
		_ = setTermios(fd, &old)
	}
}

func ioctl(fd int, req uintptr, arg unsafe.Pointer) error {
	_, _, errno := syscall.Syscall(syscall.SYS_IOCTL, uintptr(fd), req, uintptr(arg))
	if errno != 0 {
		return errno
	}
	return nil
}
