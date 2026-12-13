#include <stdarg.h>
#include <stdio.h>
#include <string.h>

extern int stable_entry(const char *, ...);
extern int forward_stable_entry(const char *);

int check_both(va_list first, va_list second, const char *fmt) {
    char actual[80], copied[80];
    int a = vsnprintf(actual, sizeof actual, fmt, first);
    int b = vsnprintf(copied, sizeof copied, fmt, second);
    return a == b && strcmp(actual, copied) == 0 &&
           strcmp(actual, "1 2 3 4 5 6 7 8 9.5 tail") == 0;
}

int main(void) {
    const char *fmt = "%d %d %d %d %d %d %d %d %.1f %s";
    return !stable_entry(fmt, 1, 2, 3, 4, 5, 6, 7, 8, 9.5, "tail") ||
           !forward_stable_entry(fmt);
}
