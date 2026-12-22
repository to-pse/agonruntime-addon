/* Copyright (c) 2026 Tobias Erichsen
 * SPDX-License-Identifier: MIT
 */
#include <stdint.h>

/* Keep both operands variable so -O2 cannot replace division by a constant. */
__attribute__((noinline))
uint8_t divide(uint8_t dividend, uint8_t divisor)
{
    return dividend / divisor;
}

int main(void)
{
    return divide(255, 17) != 15;
}
