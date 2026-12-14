/* C examples from chapter 2 "Chronicle of failures".
 *
 * Build (for demonstration only; part of the code is intentionally vulnerable!):
 *     gcc -O0 -o overflow overflow.c   # build and run CAREFULLY
 *
 * These files are not part of the cargo project: they show what memory
 * errors look like in C, to which Rust contrasts its own model.
 */

#include <stdio.h>
#include <stdlib.h>
#include <string.h>

/* 2.1. Buffer overflow: the function does not know the length of dst. */
void copy_name(char *dst, char *src) {
    int i = 0;
    while (src[i] != '\0') {   /* copy until the null terminator */
        dst[i] = src[i];
        i++;
    }
    dst[i] = '\0';
}

/* 2.3. Use-after-free: the pointer outlives the deallocation. */
void use_after_free(void) {
    char *p = malloc(64);
    free(p);                 /* memory returned to the allocator */
    printf("%s\n", p);       /* access to freed memory */
}

int main(void) {
    /* Overflow demonstration (do NOT run in production!).
     * Note: dst is allocated only 8 bytes, but the string is longer. */
    char small[8];
    copy_name(small, "this string is much longer than eight bytes");
    printf("%s\n", small);
    return 0;
}
