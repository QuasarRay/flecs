/*
 * Benign reduction of the three x86 clearing instruction sequences.
 * The alternative metadata is shaped like Linux v7.3.8, but this fixture
 * never patches executable text. The standalone harness exercises fallback.
 */
typedef __SIZE_TYPE__ count_t;
register unsigned long current_stack_pointer __asm__("rsp");

#define OLD_LEN "772b-771b"
#define REPL_LEN "775f-774f"
#define PAD_LEN "((" REPL_LEN ")-(" OLD_LEN "))"
#define OLD(old) \
    "771:\n\t" old "\n772:\n" \
    ".skip -((" PAD_LEN ") > 0) * (" PAD_LEN "), 0x90\n773:\n"
#define RECORD(feature) \
    ".pushsection .altinstructions, \"aM\", @progbits, 14\n" \
    ".long 771b - .\n.long 774f - .\n.4byte " #feature "\n" \
    ".byte 773b - 771b\n.byte " REPL_LEN "\n.popsection\n"
#define REPLACEMENT(code) \
    ".pushsection .altinstr_replacement, \"ax\"\n" \
    "774:\n\t" code "\n775:\n.popsection\n"
#define ALT(old, code, feature) OLD(old) RECORD(feature) REPLACEMENT(code)

void clear_page_alternative(void *ptr, count_t len)
{
    __asm__ volatile(
        ALT(ALT("call __clear_pages_unrolled", "shrq $3, %%rcx; rep stosq", 1),
            "rep stosb", 2)
        : "+c"(len), "+D"(ptr), "+r"(current_stack_pointer)
        : "a"(0)
        : "cc", "memory");
}
