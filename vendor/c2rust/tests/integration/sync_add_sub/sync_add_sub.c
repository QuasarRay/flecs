static unsigned long long eval_count;
static unsigned long long *dst(unsigned long long *slot) {
    ++eval_count;
    return slot;
}
static unsigned long long amount(void) {
    ++eval_count;
    return 3;
}

unsigned long long check_sync_add_sub(void) {
    unsigned long long slot = ~0ULL;
    unsigned long long old = __sync_fetch_and_add(dst(&slot), amount());
    if (old != ~0ULL || slot != 2 || eval_count != 2)
        return 1;
    unsigned long long new = __sync_sub_and_fetch(dst(&slot), amount());
    if (new != ~0ULL || slot != new || eval_count != 4)
        return 2;

    int signed_slot = 0;
    int dec = __sync_sub_and_fetch(&signed_slot, 1);
    int prev = __sync_fetch_and_sub(&signed_slot, 1);
    int inc = __sync_add_and_fetch(&signed_slot, 5);
    return dec != -1 || prev != -1 || inc != 3 || signed_slot != 3;
}
