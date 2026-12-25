package main

import (
	"bufio"
	"strings"
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/parity/trace"
)

func TestOneBlockPrintsItsCases(t *testing.T) {
	var out strings.Builder
	tr := &trace.Trace{Out: bufio.NewWriter(&out), Only: "op EA"}
	run(tr, nil)
	if err := tr.Out.Flush(); err != nil {
		t.Fatal(err)
	}
	lines := strings.Split(strings.TrimSpace(out.String()), "\n")
	if len(lines) != opCases+1 || !strings.HasPrefix(lines[0], "0: EA ") {
		t.Fatalf("%d lines, first %q", len(lines), lines[0])
	}
}
