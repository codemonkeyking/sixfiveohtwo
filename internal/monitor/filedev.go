package monitor

import (
	"io"

	"github.com/codemonkeyking/sixfiveohtwo/internal/computer"
	"github.com/codemonkeyking/sixfiveohtwo/internal/osfs"
)

// fileDev serves the file port (ADR 0099) from the mounted root.
type fileDev struct{ fs *osfs.FS }

func info(e osfs.Entry) computer.FileInfo {
	return computer.FileInfo{Name: e.Name, Dir: e.Dir, Size: e.Size, Mtime: e.Mtime}
}

func (d fileDev) Open(p string, mode int) (int, computer.FileInfo, int) {
	h, e, err := d.fs.OpenFile(p, mode)
	return h, info(e), int(err)
}

func (d fileDev) Read(h int, buf []byte) (int, int) {
	n, e := d.fs.Read(h, buf)
	return n, int(e)
}

func (d fileDev) Write(h int, data []byte) int { return int(d.fs.Write(h, data)) }
func (d fileDev) Seek(h int, at int64) int     { return int(d.fs.Seek(h, at)) }
func (d fileDev) Close(h int) int              { return int(d.fs.CloseHandle(h)) }
func (d fileDev) CloseAll()                    { d.fs.CloseAll() }

func (d fileDev) Take(h int) (io.ReadSeekCloser, int64, int) {
	file, left, e := d.fs.Take(h)
	return file, left, int(e)
}

func (d fileDev) ReadDir(h int) (computer.FileInfo, bool, int) {
	e, ok, err := d.fs.ReadDir(h)
	return info(e), ok, int(err)
}

func (d fileDev) Chdir(p string) int  { return int(d.fs.Chdir(p)) }
func (d fileDev) Mkdir(p string) int  { return int(d.fs.Mkdir(p)) }
func (d fileDev) Cwd() string         { return d.fs.Cwd() }
func (d fileDev) Remove(p string) int { return int(d.fs.Remove(p)) }

func (d fileDev) Rename(src, dst string) int { return int(d.fs.Rename(src, dst)) }

func (d fileDev) Stat(p string) (computer.FileInfo, int) {
	e, err := d.fs.Stat(p)
	return info(e), int(err)
}
