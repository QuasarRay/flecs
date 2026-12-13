extern int check_preserved(unsigned long long *, unsigned long long);

__asm__(".text\n"
        ".globl c2rust_store_8\n"
        ".type c2rust_store_8, @function\n"
        "c2rust_store_8:\n"
        "movq %rsp, %rbx\n"
        "andl $15, %ebx\n"
        "cmpl $8, %ebx\n"
        "jne 1f\n"
        "movq %rax, (%rcx)\n"
        "movl $-7, %ecx\n"
        "ret\n"
        "1: movl $-99, %ecx\n"
        "ret\n"
        ".size c2rust_store_8, .-c2rust_store_8\n"
        ".globl check_preserved\n"
        ".type check_preserved, @function\n"
        "check_preserved:\n"
        "pushq %rbx\n"
        "movabsq $0x1234567890abcdef, %rbx\n"
        "call translated_store\n"
        "movabsq $0x1234567890abcdef, %rdx\n"
        "cmpq %rdx, %rbx\n"
        "je 2f\n"
        "movl $-98, %eax\n"
        "2: popq %rbx\n"
        "ret\n"
        ".size check_preserved, .-check_preserved\n");

int main(void)
{
    unsigned long long out = 0;
    const unsigned long long value = 0xabcdef0187654321ULL;
    return check_preserved(&out, value) != -7 || out != value;
}
