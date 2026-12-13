static const int static_quotient = -37 / 5;
static int denominator_calls;

static int denominator(int y)
{
    ++denominator_calls;
    return y;
}

int quotient(int x, int y) { return x / y; }
int signed_remainder(int x, int y) { return x % y; }
long wide_quotient(long x, long y) { return x / y; }
long wide_remainder(long x, long y) { return x % y; }

int compound_signed(int x, long y)
{
    x /= y;
    return x;
}

int volatile_signed(volatile int *x, int y)
{
    *x %= y;
    return *x;
}

int counted_signed(int x, int y)
{
    denominator_calls = 0;
    int q = x / denominator(y);
    return 100 * denominator_calls + q + static_quotient;
}
