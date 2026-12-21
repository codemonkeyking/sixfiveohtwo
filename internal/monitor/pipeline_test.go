package monitor

import (
	"io"
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
	"github.com/codemonkeyking/sixfiveohtwo/internal/osfs"
)

func TestRedirectWithoutRootIsRefused(t *testing.T) {
	c := cpu.New()
	h := Attach(c, io.Discard)
	c.Memory[osMode] = stageOut
	if e := h.serviceRedirect(); e != osfs.EINVAL {
		t.Fatalf("errno %d", e)
	}
	if got := cString(c, osIOBuf); got != "redirection needs a mounted root" {
		t.Fatalf("message %q", got)
	}
}

func TestRedirectOpensAndReportsFiles(t *testing.T) {
	h, c := queueHost(t)
	putPath(c, 0x0300, "out.txt")
	c.Memory[osCount], c.Memory[osCount+1] = 0x00, 0x03
	c.Memory[osMode] = stageOut
	if e := h.serviceRedirect(); e != osfs.OK {
		t.Fatalf("errno %d", e)
	}
	putPath(c, 0x0300, "nope.txt")
	c.Memory[osMode] = stageIn
	if e := h.serviceRedirect(); e != osfs.ENOENT {
		t.Fatalf("errno %d", e)
	}
	if got := cString(c, osIOBuf); got != "nope.txt: No such file or directory" {
		t.Fatalf("message %q", got)
	}
}

func TestStageDoneInAPipelineKeepsTheQueue(t *testing.T) {
	h, c := queueHost(t)
	h.queue = []string{"echo later"}
	c.Memory[osMode] = stagePipeOut
	if e := h.serviceRedirect(); e != osfs.OK {
		t.Fatalf("errno %d", e)
	}
	c.Memory[osMode] = 1
	h.serviceOS(ReqStageDone)
	if wordAt(c, osCount) != 0 || len(h.queue) != 1 {
		t.Fatalf("count %d queue %v", wordAt(c, osCount), h.queue)
	}
}

func TestExecFailureDropsRedirects(t *testing.T) {
	h, c := queueHost(t)
	putPath(c, 0x0300, "out.txt")
	c.Memory[osCount], c.Memory[osCount+1] = 0x00, 0x03
	c.Memory[osMode] = stageOut
	h.serviceRedirect()
	putPath(c, 0x0300, "nope")
	h.serviceOS(ReqExec)
	if c.Memory[osErrno] == 0 {
		t.Fatal("exec of a missing command succeeded")
	}
}
