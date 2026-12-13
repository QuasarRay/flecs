typedef int (*action)(int);
struct __attribute__((packed, aligned(8))) callbacks {
    unsigned char guard;
    action copy;
};
static int increment(int x) { return x + 1; }
int checked_dispatch(int choose, int x)
{
    struct callbacks entry = { 5, choose ? increment : (action)0 };
    if (entry.copy)
        return entry.copy(x);
    return entry.copy == 0 ? entry.guard : -1;
}
