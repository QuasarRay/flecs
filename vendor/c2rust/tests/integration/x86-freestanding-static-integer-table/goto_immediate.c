enum { WIDTH = 2 };
#define SHIFT (((8ul * sizeof(unsigned long)) - WIDTH) * (WIDTH != 0))
#define MASK ((1ul << WIDTH) - 1)

struct field {
    unsigned width, shift, mask;
    const unsigned *base;
    const char *name;
};

static const unsigned radix = 10;
static const struct field fields[] = {
    { WIDTH, SHIFT, MASK, &radix, "zone" },
};

unsigned decode_field(unsigned long bits)
{
    return fields[0].width * 100 + ((bits >> fields[0].shift) & fields[0].mask)
        * *fields[0].base + fields[0].name[0];
}

/* Linux perf uses this shape to set its initial mmap lock limit. */
enum { PAGE_SHIFT = 12 };
#define PAGE_SIZE (1ul << PAGE_SHIFT)
static int mmap_lock_kib = 512 + (PAGE_SIZE / 1024);
static unsigned tail_bytes = (PAGE_SIZE + 17ul) % 1024;
unsigned read_page_limits(void)
{
    return mmap_lock_kib + tail_bytes;
}
