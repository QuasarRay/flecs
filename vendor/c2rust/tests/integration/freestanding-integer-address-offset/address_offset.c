#define DELTA 0xdead000000000000UL
#define MARKER ((void *)0x122 + DELTA)
static void *const saved = MARKER;

unsigned long saved_address(void)
{
    return (unsigned long)saved;
}

unsigned long subtracted_address(void)
{
    return (unsigned long)((void *)0x140 - 0x20UL);
}

struct link {
    struct link *next, *prev;
};
struct work_marker {
    struct { struct link entry; } work;
    struct { void *next; } timer;
};
static struct work_marker job = {
    .work.entry = { &job.work.entry, &job.work.entry },
    .timer.next = (void *)0x300 + DELTA,
};

unsigned long saved_timer(void)
{
    if (job.work.entry.next != &job.work.entry ||
        job.work.entry.prev != &job.work.entry)
        return 0;
    return (unsigned long)job.timer.next;
}

static int real_items[2] = { 11, 23 };

int actual_object_offset(void)
{
    return *(int *)((void *)real_items + sizeof(int));
}
