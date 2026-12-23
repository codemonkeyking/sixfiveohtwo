//go:build !unix

package movie

import "syscall"

func ownGroup() *syscall.SysProcAttr { return nil }
