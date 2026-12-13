extern int from_a(int);
extern int from_b(int);
int main(void) {
    return from_a(10) != 11 || from_b(10) != 9;
}
