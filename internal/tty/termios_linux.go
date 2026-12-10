//go:build linux

package tty

import (
	"syscall"
	"unsafe"
)

func getTermios(fd int) (syscall.Termios, error) {
	var state syscall.Termios
	err := ioctl(fd, syscall.TCGETS, unsafe.Pointer(&state))
	return state, err
}

func setTermios(fd int, state *syscall.Termios) error {
	return ioctl(fd, syscall.TCSETS, unsafe.Pointer(state))
}
