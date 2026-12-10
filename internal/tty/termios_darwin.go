//go:build darwin || freebsd || netbsd || openbsd

package tty

import (
	"syscall"
	"unsafe"
)

func getTermios(fd int) (syscall.Termios, error) {
	var state syscall.Termios
	err := ioctl(fd, syscall.TIOCGETA, unsafe.Pointer(&state))
	return state, err
}

func setTermios(fd int, state *syscall.Termios) error {
	return ioctl(fd, syscall.TIOCSETA, unsafe.Pointer(state))
}
