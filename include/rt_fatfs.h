/* Copyright (c) 2026 Tobias Erichsen
 * SPDX-License-Identifier: MIT */
#ifndef RT_FATFS_H
#define RT_FATFS_H

#include <agon/mos.h>

#ifdef __cplusplus
extern "C" {
#endif

/* Write to an open FIL. actual must point to separate writable storage.
 * Both FR_OK and *actual == length are required for a complete write.
 * On error, *actual still receives the count reported by MOS. */
uint8_t rt_ffs_write(FIL *file, const char *buffer, uint24_t length,
                     uint24_t *actual);

#ifdef __cplusplus
}
#endif
#endif
