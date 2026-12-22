/* Copyright (c) 2026 Tobias Erichsen
 * SPDX-License-Identifier: MIT */

/* The model supplies both addresses and calls these linked functions. */
unsigned iy_target(unsigned a, unsigned b, unsigned c) { return a - b + c; }
unsigned hl_target(unsigned a, unsigned b, unsigned c) { return a + b - c; }

/* With three arguments agondev 0.23 -O2 uses IY for the function pointer.
 * Consume the result so this cannot become a tail jump. */
unsigned call_iy(unsigned (*fn)(unsigned, unsigned, unsigned),
                 unsigned a, unsigned b, unsigned c) {
    return fn(a, b, c) + 1;
}
