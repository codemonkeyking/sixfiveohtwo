/* The first routine at the start of the file, which is loaded at $1000, then
   what it reaches. Variables that begin as 0 are not in the file. */
ENTRY(run)
SECTIONS
{
  . = 0x1000;
  .text : { KEEP(*(.text.run)) *(.text .text.*) *(.rodata .rodata.*) *(.data .data.*) }
  .bss : { . = ALIGN(4); *(.bss .bss.*) *(COMMON) }
  /DISCARD/ : { *(.comment) *(.eh_frame) *(.note*) }
}
