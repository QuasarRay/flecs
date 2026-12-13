register unsigned long stack_pointer asm("rsp");

#define CALL_RESULT(p) ({ \
    int status; \
    register unsigned long payload asm("%rdx"); \
    asm volatile("call c2rust_suffix_%c[size]" \
                 : "=a"(status), "=r"(payload), "+r"(stack_pointer) \
                 : "0"(p), [size] "i"(sizeof(*(p))) : "cc"); \
    status == -7 ? payload : 0; \
})

unsigned long symbol_for_u32(const unsigned int *p) { return CALL_RESULT(p); }
unsigned long symbol_for_u64(const unsigned long long *p) { return CALL_RESULT(p); }
