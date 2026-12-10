package tty

import (
	"io"
	"os"
)

func Raw(in io.Reader) func() {
	file, ok := in.(*os.File)
	if !ok {
		return func() {}
	}
	return makeRawFile(file)
}
