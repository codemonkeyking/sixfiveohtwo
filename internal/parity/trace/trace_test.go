package trace

import "testing"

// crates/trace has the same values in its tests.
func TestRandomIsSplitmix64(t *testing.T) {
	r := Random{0}
	for _, want := range []uint64{0xe220a8397b1dcdaf, 0x6e789e6aa1b965f4, 0x06c45d188009454f} {
		if got := r.Next(); got != want {
			t.Fatalf("%016X, want %016X", got, want)
		}
	}
}

func TestDigestIsFNV1a(t *testing.T) {
	for text, want := range map[string]uint64{
		"":       0xcbf29ce484222325,
		"a":      0xaf63dc4c8601ec8c,
		"foobar": 0x85944171f73967e8,
	} {
		if got := Digest(Basis, []byte(text)); got != want {
			t.Fatalf("%q: %016X, want %016X", text, got, want)
		}
	}
}
