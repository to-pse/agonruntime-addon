/* Copyright (c) 2026 Tobias Erichsen
 * SPDX-License-Identifier: MIT */
#include <rt_fatfs.h>
#include <stddef.h>
#include <stdio.h>

/* MOS 3, ADL: tiny, writable FatFS with 32-bit file sizes and sector IDs. */
_Static_assert(sizeof(uint24_t) == 3 && sizeof(void *) == 3, "ADL");
_Static_assert(sizeof(FFOBJID) == 15 && offsetof(FFOBJID, objsize) == 11, "FFOBJID");
_Static_assert(sizeof(FIL) == 36 && offsetof(FIL, obj) == 0 &&
               offsetof(FIL, flag) == 15 && offsetof(FIL, err) == 16 &&
               offsetof(FIL, fptr) == 17 && offsetof(FIL, clust) == 21 &&
               offsetof(FIL, sect) == 25 && offsetof(FIL, dir_sect) == 29 &&
               offsetof(FIL, dir_ptr) == 33, "FIL");
_Static_assert(sizeof(FILINFO) == 278 && offsetof(FILINFO, fsize) == 0, "FILINFO");

static const char path[] = "/rt04.dat";
static char block[0x10003];

int main(int argc, char **argv) {
    struct { uint8_t before; FIL file; uint8_t after; } guard = {0x35, {0}, 0x53};
    FILINFO info;
    uint24_t actual = 0xffffff;
    if (argc == 2 && argv[1][0] == 'i') {
        /* An allocated but unopened FIL must fail validation. */
        if (rt_ffs_write(&guard.file, block, 1, &actual) != FR_INVALID_OBJECT ||
            actual != 0 || ffs_fclose(&guard.file) != FR_INVALID_OBJECT) return 1;
        puts("INVALID OK");
        return 0;
    }
    int expect_short = argc == 2 && argv[1][0] == 's';
    uint8_t status = ffs_fopen(&guard.file, path, FA_WRITE | FA_CREATE_NEW);
    if (status == FR_EXIST) {
        puts("EXISTS");
        return 0;
    }
    if (status != FR_OK) return 1;

    block[0] = 'A';
    block[0xffff] = 'B';
    block[0x10000] = 'C';
    block[0x10002] = 'D';
    status = rt_ffs_write(&guard.file, block, sizeof block, &actual);
    uint8_t closed = ffs_fclose(&guard.file);
    if (status != FR_OK || closed != FR_OK ||
        guard.before != 0x35 || guard.after != 0x53) return 1;
    if (expect_short ? (!actual || actual >= sizeof block) : actual != sizeof block)
        return 1;
    if (ffs_stat(&info, path) != FR_OK || info.fsize != actual) return 1;

    FIL duplicate = {0};
    status = ffs_fopen(&duplicate, path, FA_WRITE | FA_CREATE_NEW);
    if (status == FR_OK) ffs_fclose(&duplicate);
    if (status != FR_EXIST) return 1;
    puts(expect_short ? "SHORT OK" : "FATFS OK");
    return 0;
}
