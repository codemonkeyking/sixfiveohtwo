//go:build unix

package movie

import "syscall"

// ownGroup keeps a child out of the terminal's process group.
func ownGroup() *syscall.SysProcAttr { return &syscall.SysProcAttr{Setpgid: true} }
