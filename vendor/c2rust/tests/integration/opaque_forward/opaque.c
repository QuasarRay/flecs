struct opaque_record;
union opaque_union;
extern int read_opaque(struct opaque_record *, union opaque_union *);
extern struct opaque_record *opaque_echo(struct opaque_record *);
int translated_opaque_probe(struct opaque_record *record, union opaque_union *data) {
    if (opaque_echo(record) != record)
        return -1;
    return read_opaque(record, data);
}
