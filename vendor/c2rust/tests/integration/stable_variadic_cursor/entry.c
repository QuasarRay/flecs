#include <stdarg.h>

extern int check_both(va_list first, va_list second, const char *fmt);

int stable_entry(const char *fmt, ...) {
    va_list initial;
    va_list copy;
    va_start(initial, fmt);
    va_copy(copy, initial);
    int ok = check_both(initial, copy, fmt);
    va_end(copy);
    va_end(initial);
    return ok;
}

int forward_stable_entry(const char *fmt) {
    return stable_entry(fmt, 1, 2, 3, 4, 5, 6, 7, 8, 9.5, "tail");
}
