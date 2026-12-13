extern unsigned long alternative_constant(void);
int main(void) { return alternative_constant() != 0x123456789abUL; }
