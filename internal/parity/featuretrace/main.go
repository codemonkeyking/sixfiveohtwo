// Command featuretrace is the Go side of `make parity` for the feature files
// (ADR 0141). It prints every scenario and step as the parser that Godog uses
// reads them. crates/features/examples/featuretrace.rs does the same in Rust;
// see cputrace for the rules.
//
//	featuretrace [-block file] file.feature ...
package main

import (
	"flag"
	"fmt"
	"os"
	"path/filepath"
	"strings"

	gherkin "github.com/cucumber/gherkin/go/v42"
	messages "github.com/cucumber/messages/go/v34"

	"github.com/codemonkeyking/sixfiveohtwo/internal/parity/trace"
)

// quote writes a line end and a backslash so that a text stays on its line.
func quote(text string) string {
	return strings.NewReplacer(`\`, `\\`, "\n", `\n`).Replace(text)
}

// pickles gives the scenarios of a file, with outlines written out.
func pickles(path string) ([]*messages.Pickle, error) {
	text, err := os.ReadFile(path)
	if err != nil {
		return nil, err
	}
	n := 0
	id := func() string { n++; return fmt.Sprint(n) }
	document, err := gherkin.ParseGherkinDocument(strings.NewReader(string(text)), id)
	if err != nil {
		return nil, fmt.Errorf("%s: %w", path, err)
	}
	return gherkin.Pickles(*document, path, id), nil
}

func main() {
	block := flag.String("block", "", "print the scenarios of this file in full")
	flag.Parse()
	trace.Run(*block, func(t *trace.Trace) {
		for _, path := range flag.Args() {
			scenarios, err := pickles(path)
			if err != nil {
				fmt.Fprintln(os.Stderr, "featuretrace:", err)
				os.Exit(1)
			}
			t.Block(filepath.Base(path), func(_ *trace.Random, line func(string)) {
				for _, scenario := range scenarios {
					line("scenario " + quote(scenario.Name))
					for _, step := range scenario.Steps {
						line("step " + quote(step.Text))
						if a := step.Argument; a != nil && a.DocString != nil {
							line("doc " + quote(a.DocString.Content))
						} else if a != nil {
							line("table")
						}
					}
				}
			})
		}
	})
}
