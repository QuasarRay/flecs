struct incomplete;
extern struct incomplete returns_incomplete(void);
void *return_function_address(void) {
    return (void *)returns_incomplete;
}
