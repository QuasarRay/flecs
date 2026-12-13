extern unsigned long long stable_entry(unsigned long long first, ...);
extern unsigned long long forward_stable_entry(unsigned long long first);
int main(void) {
    return stable_entry(21, 2.5, 6, "x") != 42 || forward_stable_entry(16) != 32;
}
