/* kernal.c: go65.h kernal bindings for the c-programs feature. */

#include <stdio.h>
#include <go65.h>

int main(void)
{
    unsigned rem;
    unsigned q;
    k_graph();
    k_hplot(10, 20, 5);
    k_text();
    q = k_udiv(120001UL, 400, &rem);
    printf("%lu %ld %u %u %u\n", k_umul(300, 400), k_smul(-300, 400), q, rem, k_usqrt(1000));
    return 0;
}
