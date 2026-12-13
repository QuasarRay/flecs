extern int quotient(int, int);
extern int signed_remainder(int, int);
extern long wide_quotient(long, long);
extern long wide_remainder(long, long);
extern int compound_signed(int, long);
extern int volatile_signed(volatile int *, int);
extern int counted_signed(int, int);

int main(void)
{
    int v = -37;
    return quotient(-37, 5) != -7 || quotient(37, -5) != -7 ||
           quotient(-37, -5) != 7 || signed_remainder(-37, 5) != -2 ||
           signed_remainder(37, -5) != 2 || wide_quotient(-0x100000005L, 3) != -1431655767L ||
           wide_remainder(-0x100000005L, 3) != 0 ||
           compound_signed(-37, 5) != -7 || compound_signed(-37, 1L << 32) != 0 ||
           volatile_signed(&v, 5) != -2 || v != -2 || counted_signed(-37, 5) != 86;
}
