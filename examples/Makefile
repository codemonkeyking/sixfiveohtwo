# make (ADR 0095): `make` builds hello from hello.c in three steps (cpp, mcc,
# asm) and runs only the steps whose input changed. Run the result with ./hello.

hello: hello.asm
	asm $<

hello.asm:

%.i: %.c
	cpp $< > $@

%.asm: %.i
	mcc $<
