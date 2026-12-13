extern int checked_dispatch(int, int);
int main(void) {
    return checked_dispatch(1, 41) != 42 || checked_dispatch(0, 17) != 5;
}
