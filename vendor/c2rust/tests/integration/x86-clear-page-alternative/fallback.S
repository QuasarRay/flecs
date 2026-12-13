.text
.globl __clear_pages_unrolled
.type __clear_pages_unrolled,@function
__clear_pages_unrolled:
    rep stosb
    ret
.size __clear_pages_unrolled, .-__clear_pages_unrolled
.section .note.GNU-stack,"",@progbits
