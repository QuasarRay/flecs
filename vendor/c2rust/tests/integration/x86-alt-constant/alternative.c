unsigned long alternative_constant(void)
{
    unsigned long result;
    asm volatile("# ALT: oldinstr\n"
                 "771: movq %2,%0\n"
                 "772:\n"
                 ".pushsection .altinstructions,\"a\"\n"
                 ".long 771b - .\n"
                 ".long 774f - .\n"
                 ".popsection\n"
                 ".pushsection .altinstr_replacement,\"ax\"\n"
                 "774: movq %3,%0\n"
                 ".popsection\n"
                 : "=r"(result)
                 : "i"(0), "i"(0x123456789abUL), "i"(0xfedcba98765UL));
    return result;
}
