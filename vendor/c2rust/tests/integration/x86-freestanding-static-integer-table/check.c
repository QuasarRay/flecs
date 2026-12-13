unsigned decode_field(unsigned long);
unsigned read_page_limits(void);
int main(void)
{
    return decode_field(3ul << 62) != 352 || read_page_limits() != 533;
}
