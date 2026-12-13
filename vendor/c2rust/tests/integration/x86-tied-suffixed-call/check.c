#include <stdint.h>

extern unsigned long symbol_for_u32(const unsigned int *);
extern unsigned long symbol_for_u64(const unsigned long long *);

__asm__(".text\n"
        ".globl c2rust_suffix_4\n"
        ".type c2rust_suffix_4, @function\n"
        "c2rust_suffix_4:\n"
        "movq %rax, %rdx\n"
        "addq $4, %rdx\n"
        "movl $-7, %eax\n"
        "ret\n"
        ".size c2rust_suffix_4, .-c2rust_suffix_4\n"
        ".globl c2rust_suffix_8\n"
        ".type c2rust_suffix_8, @function\n"
        "c2rust_suffix_8:\n"
        "movq %rax, %rdx\n"
        "addq $8, %rdx\n"
        "movl $-7, %eax\n"
        "ret\n"
        ".size c2rust_suffix_8, .-c2rust_suffix_8\n");

int main(void)
{
    uintptr_t bits = UINT64_C(0x0000123456789abc);
    return symbol_for_u32((const unsigned int *)bits) != bits + 4
        || symbol_for_u64((const unsigned long long *)bits) != bits + 8;
}
