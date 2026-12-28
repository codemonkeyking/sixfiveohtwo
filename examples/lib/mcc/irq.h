/* irq.h for mcc (ADR 0177): a C function that the interval timer calls, in
 * irq.asm. */

/* irq_every calls f every so many cycles (17050 is a 60th of a second), whatever
 * the program does meanwhile. f must end well before the next call. It may use
 * int and char, globals, and functions of the program that do the same. It must
 * not use long, call through a pointer, or call the kernal or a library, but
 * for tune_tick of tune.h, and f
 * and what it calls must be in main memory, not in an overlay. */
void irq_every(unsigned cycles, void (*f)(void));

/* irq_stop ends that. The timer is free again. */
void irq_stop(void);
