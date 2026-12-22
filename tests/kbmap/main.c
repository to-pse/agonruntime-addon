/* Copyright (c) 2026 Tobias Erichsen
 * SPDX-License-Identifier: MIT */
#include <agon/mos.h>
#include <agon/vdp.h>
#include <stdio.h>

_Static_assert(sizeof(uint8_t *) == 3, "ADL pointer");
_Static_assert(_Generic(&mos_getkbmap, uint8_t *(*)(void): 1, default: 0),
               "SDK keyboard map signature");

/* Run with no key transitions: these two reads are not atomic. */
const volatile uint8_t *checked_map(void) {
    const volatile uint8_t *map = mos_getkbmap();
    if (!map || map != mos_getkbmap()) return NULL;
    for (uint8_t i = 0; i < 16; ++i) {
        if (map[i] != vdp_getKeyMap(i)) return NULL;
    }
    return map;
}

int main(void) {
    const volatile uint8_t *map = checked_map();
    if (!map) {
        puts("KBMAP FAIL");
        return 1;
    }
    /* Show the full address for comparison with the running firmware's map. */
    const uint8_t *bytes = (const uint8_t *)&map;
    static const char hex[] = "0123456789ABCDEF";
    char text[] = "KBMAP 000000 OK";
    for (uint8_t i = 0; i < 3; ++i) {
        uint8_t b = bytes[2-i];
        text[6+2*i] = hex[b >> 4];
        text[7+2*i] = hex[b & 15];
    }
    puts(text);
    return 0;
}
