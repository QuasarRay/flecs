#include <stdint.h>

extern int translated_stack_call(const void *);

__asm__(".text\n"
        ".globl c2rust_stack_width_thunk\n"
        ".type c2rust_stack_width_thunk, @function\n"
        "c2rust_stack_width_thunk:\n"
        "shrq $32, %rax\n"
        "ret\n"
        ".size c2rust_stack_width_thunk, .-c2rust_stack_width_thunk\n");

int main(void)
{
    const void *positive = (const void *)(uintptr_t)UINT64_C(0x0000123456789abc);
    const void *negative = (const void *)(uintptr_t)UINT64_C(0xffffffeeaabbccdd);
    if (translated_stack_call(positive) != 0x1234)
        return 1;
    if (translated_stack_call(negative) != -18)
        return 2;
    return translated_stack_call(0) != 0;
}
