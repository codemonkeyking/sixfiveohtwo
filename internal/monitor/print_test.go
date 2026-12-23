package monitor_test

import "testing"

const sayAsm = `* = $A000
  LDA #<one
  STA TXTPTR
  LDA #>one
  STA TXTPTRH
  JSR KPRINT
  LDA #<two
  STA TXTPTR
  LDA #>two
  STA TXTPTRH
  LDA #5
  STA LINLEN
  LDA #0
  STA LINLENH
  JSR KPRINTN
  LDA #$0D
  JMP KCOUT
one:
  .text "one"
  .byte 10
  .text "two"
  .byte 13, 0
two:
  .text "three!"
`

// The session shows text printed through PRINT and PRINTN once, as it shows
// each COUT character, and a redirect sends it to the file instead.
func TestSessionShowsBlockPrints(t *testing.T) {
	s := newOS(t, map[string]string{"bin/say.asm": ".include \"@INC@/kernal.asm\"\n" + sayAsm})
	s.want("say", "say\none\ntwo\nthree\n/$ ")
	s.want("say > f.txt", "say > f.txt\n/$ ")
	if got := s.file("f.txt"); got != "one\ntwo\nthree\n" {
		t.Fatalf("file holds %q", got)
	}
}
