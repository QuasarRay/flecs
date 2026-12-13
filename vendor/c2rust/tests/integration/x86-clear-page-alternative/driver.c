typedef __SIZE_TYPE__ count_t;
extern void clear_page_alternative(void *ptr, count_t len);

int main(void)
{
    static const count_t sizes[] = { 0, 8, 24, 64 };
    for (count_t k = 0; k < sizeof(sizes) / sizeof(sizes[0]); ++k) {
        unsigned char bytes[96];
        for (count_t i = 0; i < sizeof(bytes); ++i)
            bytes[i] = 0x5a;
        clear_page_alternative(bytes + 8, sizes[k]);
        for (count_t i = 0; i < sizeof(bytes); ++i) {
            unsigned char expected = i >= 8 && i < 8 + sizes[k] ? 0 : 0x5a;
            if (bytes[i] != expected)
                return (int)(k + 1);
        }
    }
    return 0;
}
