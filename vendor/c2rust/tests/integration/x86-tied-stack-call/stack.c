register unsigned long stack_pointer asm("rsp");

int translated_stack_call(const void *p)
{
    int status;
    asm volatile("call c2rust_stack_width_thunk"
                 : "=a"(status), "+r"(stack_pointer)
                 : "0"(p) : "cc");
    return status;
}
