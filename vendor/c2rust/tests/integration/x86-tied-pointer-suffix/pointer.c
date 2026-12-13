register unsigned long stack_pointer asm("rsp");

void *pointer_result(void *const *p)
{
    int status;
    register unsigned long payload asm("%rdx");
    asm volatile("call c2rust_pointer_suffix_%c[size]"
                 : "=a"(status), "=r"(payload), "+r"(stack_pointer)
                 : "0"(p), [size] "i"(sizeof(*p)) : "cc");
    return status == -7 ? (void *)payload : (void *)0;
}
