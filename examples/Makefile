# make (ADR 0095): `make` builds hello.asm from hello.c in two steps and
# runs only the steps whose input changed. Run the result with ./hello.asm.

hello.asm:

%.i: %.c
	cpp $< > $@

%.asm: %.i
	mcc $<
