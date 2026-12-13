unsigned sum_four(const unsigned *input)
{
    unsigned total = 0;
#pragma clang loop unroll(full)
    for (unsigned i = 0; i < 4; ++i)
        total += input[i];
    return total;
}

static unsigned until_zero_ignoring_odds(const unsigned *input)
{
    unsigned total = 0;
#pragma clang loop unroll(full)
    for (unsigned i = 0; i < 4; ++i) {
        const unsigned value = input[i];
        if (value == 0)
            break;
        if (value & 1)
            continue;
        total += value;
    }
    return total;
}

int main(void)
{
    const unsigned values[4] = { 2, 4, 8, 16 };
    const unsigned wrapping[4] = { ~0U, 1, 2, 3 };
    const unsigned branchy[4] = { 2, 3, 0, 16 };
    if (sum_four(values) != 30)
        return 1;
    if (sum_four(wrapping) != 5)
        return 2;
    if (until_zero_ignoring_odds(branchy) != 2)
        return 3;
    return 0;
}
