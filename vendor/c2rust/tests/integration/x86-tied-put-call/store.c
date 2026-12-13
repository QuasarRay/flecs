register unsigned long stack_pointer asm("rsp");

int translated_store(unsigned long long *dst, unsigned long long value)
{
    register unsigned long long data asm("%rax") = value;
    int status;
    asm volatile("call c2rust_store_%c[size]"
                 : "=c"(status), "+r"(stack_pointer)
                 : "0"(dst), "r"(data), [size] "i"(sizeof(*dst))
                 : "ebx");
    return status;
}
