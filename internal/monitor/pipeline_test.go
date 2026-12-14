package monitor

import (
	"reflect"
	"testing"
)

func TestParseLine(t *testing.T) {
	cases := []struct {
		line string
		want []stage
		msg  string
	}{
		{"ls  -l", nil, ""},
		{"echo hi > out.txt", []stage{{words: []string{"echo", "hi"}, out: "out.txt"}}, ""},
		{"cat < a > b", []stage{{words: []string{"cat"}, in: "a", out: "b"}}, ""},
		{"cat < a | more", []stage{{words: []string{"cat"}, in: "a"}, {words: []string{"more"}}}, ""},
		{"ls |", nil, "missing command near |"},
		{"| more", nil, "missing command near |"},
		{"ls | | more", nil, "missing command near |"},
		{"> x", nil, "missing command"},
		{"cat >", nil, "missing file after >"},
		{"cat < | more", nil, "missing file after <"},
		{"cat > a > b", nil, "too many redirects"},
		{"ls > a | more", nil, "misplaced redirect"},
		{"ls | more < a", nil, "misplaced redirect"},
	}
	for _, tc := range cases {
		got, msg := parseLine(tc.line)
		if msg != tc.msg || !reflect.DeepEqual(got, tc.want) {
			t.Errorf("%q: %+v %q", tc.line, got, msg)
		}
	}
}
