/* crc.c - a CRC of 16 bits: shifts and bits of an unsigned. */
#include <stdio.h>
#include <stdlib.h>

unsigned char data[64];

unsigned crc(REGISTER const unsigned char* p, REGISTER unsigned char n)
{
    REGISTER unsigned sum = 0xFFFFu;
    REGISTER unsigned char bit;

    while (n != 0) {
        sum ^= (unsigned)*p << 8;
        for (bit = 0; bit < 8; ++bit) {
            if (sum & 0x8000u) {
                sum = (sum << 1) ^ 0x1021;
            } else {
                sum <<= 1;
            }
        }
        ++p;
        --n;
    }
    return sum;
}

int run(void)
{
    REGISTER unsigned char i;

    for (i = 0; i < 64; ++i) {
        data[i] = i ^ 0x5A;
    }
    return crc(data, 64);
}

int main(int argc, char* argv[])
{
    int times;
    int result = 0;

    for (times = argc > 1 ? atoi(argv[1]) : 1; times > 0; --times) {
        result = run();
    }
    printf("%d\n", result);
    return 0;
}
