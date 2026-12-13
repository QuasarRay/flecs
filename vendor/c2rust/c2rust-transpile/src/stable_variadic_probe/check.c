#include <stdarg.h>
#include <stdio.h>
#include <string.h>

extern int bridge(void *, ...);
int check_cursor(void *copy, void *original, const char *fmt) {
    char first[128], second[128];
    int a = vsnprintf(first, sizeof first, fmt, *(va_list *)copy);
    int b = vsnprintf(second, sizeof second, fmt, *(va_list *)original);
    return a == b && strcmp(first, second) == 0 &&
           strcmp(first, "1 2 3 4 5 6 7 8 9 10 2.5 later") == 0;
}
int main(void) {
    return bridge((void *)"%d %d %d %d %d %d %d %d %d %d %.1f %s",
                  1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 2.5, "later") != 1;
}
