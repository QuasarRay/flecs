#include <stdint.h>

extern void *pointer_result(void *const *);

__asm__(".text\n"
        ".globl c2rust_pointer_suffix_8\n"
        ".type c2rust_pointer_suffix_8, @function\n"
        "c2rust_pointer_suffix_8:\n"
        "movq %rax, %rdx\n"
        "addq $8, %rdx\n"
        "movl $-7, %eax\n"
        "ret\n"
        ".size c2rust_pointer_suffix_8, .-c2rust_pointer_suffix_8\n");

int main(void)
{
    const uintptr_t bits = UINT64_C(0x0000123456789ab0);
    return (uintptr_t)pointer_result((void *const *)bits) != bits + 8;
}
