const unsigned char linker_probe_blob[] = {17, 93};

const unsigned char *probe_outer_reference(void);
const unsigned char *probe_local_reference(void);

int main(void)
{
    const unsigned char *outer = probe_outer_reference();
    const unsigned char *local = probe_local_reference();
    if (outer != linker_probe_blob || local != linker_probe_blob)
        return 1;
    return outer[0] != 17 || local[1] != 93;
}
