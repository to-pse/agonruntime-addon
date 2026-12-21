/* SPDX-License-Identifier: MIT */
#include <stdio.h>
#include <string.h>

#ifndef AGONDEV
#include "textformat.h"
#define printf rt_printf
#define snprintf rt_snprintf
#endif

/* Same 71-character boundary as the AGONZONE v0.2.0 ADL probe. */
#define FIELDS "%ld %lu %d %u %02X %c %lu %ld %10lu %%", \
    (-2147483647L-1), 4294967295UL, (-8388607-1), 16777215U, \
    0xabU, 'Q', 305419896UL, -2L, 7UL

int check_format(void) {
    static const char expected[] =
        "-2147483648 4294967295 -8388608 16777215 AB Q 305419896 -2          7 %";
    static const unsigned sizes[] = {0, 1, 10, 71, 72};
    static const unsigned next[] = {0, 1, 0xabcdefU, 0xffffffU};
    static const char *const pairs[] = {
        "305419896/0", "305419896/1", "305419896/11259375", "305419896/16777215"
    };
    char buf[74];
    if (snprintf(NULL, 0, FIELDS) != 71) return 1;
    for (unsigned i = 0; i < sizeof sizes / sizeof sizes[0]; ++i) {
        unsigned n = sizes[i];
        memset(buf, '#', sizeof buf);
        if (snprintf(buf + 1, n, FIELDS) != 71) return 1;
        if (buf[0] != '#' || buf[n + 1] != '#') return 1;
        if (n && (buf[n] || memcmp(buf + 1, expected, n - 1))) return 1;
    }
    for (unsigned i = 0; i < sizeof next / sizeof next[0]; ++i) {
        int count = snprintf(buf, sizeof buf, "%lu/%u", 305419896UL, next[i]);
        if (count != (int)strlen(pairs[i]) || strcmp(buf, pairs[i])) return 1;
    }
    if (snprintf(buf, sizeof buf, "%3s|%-3s|%4u", "A", "B", 7U) != 12 ||
        strcmp(buf, "  A|B  |   7")) return 1;
    return printf("format %lu %u OK", 305419896UL, 16777215U) == 28 ? 0 : 1;
}

#ifndef AGONDEV
int main(void) {
    int status = check_format();
    putchar('\n');
    return status;
}
#endif
