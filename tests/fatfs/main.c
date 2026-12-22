/* Copyright (c) 2026 Tobias Erichsen
 * SPDX-License-Identifier: MIT */
#include <rt_fatfs.h>
#include <stddef.h>
#include <stdio.h>
#include <string.h>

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

/* Use a fresh volume, optionally with only 8192 bytes left. */
static int roundtrip(int short_write) {
    static const char name[] = "/rt06.dat";
    static char copy[sizeof block + 1];
    struct { uint8_t before; FIL file; uint8_t after; } guard = {0x35, {0}, 0x53};
    FIL *f = &guard.file;
    uint24_t expected = short_write ? 8192 : sizeof block;
    for (uint24_t i = 0; i < sizeof block; ++i)
        block[i] = (char)(i ^ (i >> 8) ^ (i >> 16));
    if (ffs_fopen(f, name, FA_WRITE | FA_CREATE_NEW) != FR_OK) return 1;
    int ok = !ffs_fwrite(f, block, 0) && !f->fptr && ffs_ferror(f) == FR_OK &&
             ffs_fwrite(f, block, sizeof block) == expected &&
             ffs_ferror(f) == FR_OK && f->fptr == expected;
    if (ffs_fclose(f) != FR_OK || !ok) return 2;

    if (ffs_fopen(f, name, FA_READ) != FR_OK) return 3;
    copy[0] = copy[expected] = '!';
    ok = !ffs_feof(f) && !ffs_fread(f, copy, 0) && !f->fptr && copy[0] == '!' &&
         ffs_fread(f, copy, expected) == expected && ffs_feof(f) == 1 &&
         !ffs_fread(f, copy + expected, 1) && copy[expected] == '!' &&
         ffs_ferror(f) == FR_OK && !memcmp(block, copy, expected);
    if (ffs_fclose(f) != FR_OK || !ok) return 4;

    if (ffs_fopen(f, name, FA_READ) != FR_OK) return 5;
    copy[expected - 1] = '!';
    ok = ffs_fread(f, copy, 1) == 1 && !ffs_feof(f) &&
         ffs_fread(f, copy + 1, expected) == expected - 1 &&
         ffs_feof(f) == 1 && ffs_ferror(f) == FR_OK &&
         copy[expected] == '!' && !memcmp(block, copy, expected);
    if (ffs_fclose(f) != FR_OK || !ok || guard.before != 0x35 || guard.after != 0x53)
        return 6;
    puts(short_write ? "SHORT RW OK" : "RW OK");
    return 0;
}

/* Deliberately truncated FAT chain: one 2 KiB cluster, directory size 4 KiB. */
static int broken_chain(void) {
    FIL file = {0};
    if (ffs_fopen(&file, "/broken.dat", FA_READ) != FR_OK) return 1;
    int ok = ffs_ferror(&file) == FR_OK && ffs_fread(&file, block, 4096) == 2048 &&
             !ffs_feof(&file) && ffs_ferror(&file) == FR_INT_ERR &&
             !ffs_fread(&file, block, 1) && ffs_ferror(&file) == FR_INT_ERR;
    if (ffs_fclose(&file) != FR_OK || !ok) return 2;
    puts("CHAIN ERROR OK");
    return 0;
}

int main(int argc, char **argv) {
    if (argc == 2 && argv[1][0] == 'r') return roundtrip(0);
    if (argc == 2 && argv[1][0] == 'q') return roundtrip(1);
    if (argc == 2 && argv[1][0] == 'e') return broken_chain();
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
