struct opaque_record { int value; };
union opaque_union { int value; double alignment; };
extern int translated_opaque_probe(struct opaque_record *, union opaque_union *);
int read_opaque(struct opaque_record *record, union opaque_union *data) {
    return record->value + data->value;
}
struct opaque_record *opaque_echo(struct opaque_record *record) {
    return record;
}
int main(void) {
    struct opaque_record record = { 12 };
    union opaque_union data = { .value = 30 };
    return translated_opaque_probe(&record, &data) != 42;
}
