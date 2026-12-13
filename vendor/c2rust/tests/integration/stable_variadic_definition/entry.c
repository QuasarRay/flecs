unsigned long long stable_entry(unsigned long long first, ...) {
    return first * 2;
}
unsigned long long forward_stable_entry(unsigned long long first) {
    return stable_entry(first, 9.0, 7);
}
