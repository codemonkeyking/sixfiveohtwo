/* sizes.c: what the first half of the compiler assumes of the processor (ADR 0206).
 * Nothing else there may know these numbers. An int has 16 bits everywhere, so
 * that a program gives the same results. */

#define INTSIZE   2
#define PTRSIZE   2
#define ALIGNMENT 1       /* 2: what is not made of bytes begins at an even address */
#define MAXDATA   40000UL /* bytes of globals: more cannot fit */
