#include <stdint.h>

extern int64_t stable_entry(int32_t, int64_t, uint32_t, uint64_t, const char *, ...);
extern int64_t forward_stable_entry(void);

int main(void) {
    int64_t c_call = stable_entry(-3, -8589934593L, 0xf0000007U, 0xf000000000000007UL, "ok", 11.5);
    return c_call != -8589934596L || forward_stable_entry() != c_call;
}
