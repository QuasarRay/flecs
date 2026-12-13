static inline const unsigned char *earlier_local_declaration(void)
{
    extern const unsigned char linker_probe_blob[];
    return linker_probe_blob;
}

extern const unsigned char linker_probe_blob[];

const unsigned char *probe_outer_reference(void)
{
    return linker_probe_blob;
}

const unsigned char *probe_local_reference(void)
{
    return earlier_local_declaration();
}
