#include <stdint.h>

int64_t stable_entry(int32_t level, int64_t column,
                     uint32_t mask, uint64_t id, const char *fmt, ...) {
    if (level != -3 || column != -8589934593L || mask != 0xf0000007U ||
        id != 0xf000000000000007UL || fmt[0] != 'o')
        return 0;
    return column + level;
}

int64_t forward_stable_entry(void) {
    return stable_entry(-3, -8589934593L, 0xf0000007U, 0xf000000000000007UL, "ok", 11.5);
}
