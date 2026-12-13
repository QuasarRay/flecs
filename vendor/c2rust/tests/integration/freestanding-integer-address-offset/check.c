extern unsigned long saved_address(void);
extern unsigned long subtracted_address(void);
extern unsigned long saved_timer(void);
extern int actual_object_offset(void);
int main(void)
{
    return saved_address() != 0xdead000000000122UL || subtracted_address() != 0x120UL ||
           saved_timer() != 0xdead000000000300UL || actual_object_offset() != 23;
}
