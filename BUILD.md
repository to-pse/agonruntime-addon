# Building agonruntime-addon

Use GNU Make, standard Unix tools and the Linux
[agondev v0.23 SDK](https://github.com/AgonPlatform/agondev/releases/tag/v0.23).
Put its `bin/` first on `PATH`. Check `agondev-config --prefix` and
`agondev-config --makefile` against that installation; `--version` alone
identifies the config utility. Target: eZ80 ADL, MOS 3.0+.

## Standalone build

```sh
make clean
make runtime
```

`make` defaults to `runtime`. Under `obj/agonruntime-addon-<version>/`
it builds `src/setflag.o`, `startup/{crt0,arg_processing,static_exit}.o`
and a local `libagon.a` containing `textformat.o` followed by the members
of [sources.mk](sources.mk) in order. In 0.1.5 these are 144 SDK objects
and the independent `indcall_iy.o` and `rt_ffs_write.o` (147 members total).
This builds link inputs only.

## Application integration

AGONOIDS and AGONZONE use a separate `../agonruntime-addon` tree beside
the game. Set `AGONRUNTIME_ADDON_DIR` to an absolute path for another
location. Their other sibling trees are `../agonvec` (`AGONVEC_DIR`)
and, for optimized AGONZONE only, `../ez80math` (`EZ80MATH_DIR`).
Neither is required to build the runtime.

The game checks `AGONRUNTIME_ADDON_VERSION` in [runtime.mk](runtime.mk)
after inclusion. Record the full Git commit of each component with the
game's build instructions. Verify `git rev-parse HEAD` in each clean
checkout against that pin; a version check alone does not select a commit.
For a source package, use `git archive` at each recorded commit and unpack
the complete trees as siblings. Supply the commit IDs, archive hashes and
agondev 0.23 build settings separately from the archives.

In the application Makefile, set both switches before the SDK rules and
include the runtime immediately afterwards, before expanding `CFLAGS`:

```make
NAME := mygame
AGONRUNTIME_ADDON_DIR ?= ../agonruntime-addon
LDHAS_ARG_PROCESSING := 1
LDHAS_EXIT_HANDLER := 1
include $(shell agondev-config --makefile)
include $(AGONRUNTIME_ADDON_DIR)/runtime.mk
ifneq ($(AGONRUNTIME_ADDON_VERSION),0.1.5)
$(error AGONRUNTIME-ADDON 0.1.5 required)
endif
```

Build the application with `make`. The fragment locates itself and uses
the application's `OBJDIR` for private runtime outputs. Use separate object
directories for build variants. It selects local headers and `linker.conf`
and replaces the SDK library search with explicit runtime inputs after
application libraries. Keep SDK archives and `-l agon` out of `LIBS`;
unprovided symbols must fail the link. Do not compile duplicate startup,
`setflag` or formatter sources.

Include `<stdio.h>` for `printf` and `snprintf`, or `"textformat.h"` for
incremental helpers. Keep both `-fno-builtin-*` formatter flags. Rebuild
all callers together: `TextFormat` includes output state.

## Relinking

Start from the matching source archives. Edit the runtime sources in a
working copy, retaining the package version expected by the application.
Point `AGONRUNTIME_ADDON_DIR` at that copy for both `make clean` and `make`
in the application root with the same configuration. Also clean after changing
the SDK or runtime revision. Inspect `$(BINDIR)/$(NAME).map`: the four
direct objects and archive must come from `$(RT_DIR)`. Check `__setflag`
in `src/setflag.o` and, when used, `_printf` and `_snprintf` in
`libagon.a(textformat.o)`. Indirect calls through IY should resolve to
`libagon.a(indcall_iy.o)` and calls through HL to `libagon.a(indcallhl.o)`.
Install the final `$(NAME).bin` on the target
according to the application instructions. Ship a complete, buildable
snapshot including the runtime sources, other selected dependencies,
build and installation instructions and [notices](README.md#distribution).

## Regression fixture

With the SDK on `PATH`, run these from the repository root. The test
application is a regular consumer; it builds its own runtime.

```sh
make -C tests clean
make -C tests host
make -C tests
```

`host` checks the formatter with GCC 14.2 and UBSan using native argument
widths. `tests/bin/rtcheck.bin` is the ADL binary. For a manual MOS 3+
check, copy it to SD and run `RUNBIN rtcheck.bin t` (expect
`format 305419896 16777215 OK` then `Ok`) and `RUNBIN rtcheck.bin n`
(expect `CBASA` then `Ok`). These checks also work in Fab CLI
1.3.0-beta1 with a MOS 3 image. Mode `p` is for the CPU model only.

Mode `i` copies stdin to stdout until EOF. On MOS 3 put the output
redirection **first**, e.g. `RUNBIN rtcheck.bin i >copy.txt <in.txt`
with an existing input file and a disposable destination. Otherwise MOS
can expand `<in.txt >` before the runtime sees it. With only `>copy.txt`
the program still reads from the console.

For automated execution, obtain the separate
[ez80 v0.9.2](https://github.com/tomm/ez80/tree/v0.9.2) sources and set
`EZ80_SRC` to their root. Use the same `rustc` for both steps (tested
with 1.85.1, a host linker and Python 3.13; Python 3.10+ required).

```sh
mkdir -p tests/obj
rustc --edition=2018 --crate-name ez80 --crate-type rlib -O \
    "$EZ80_SRC/src/lib.rs" -o tests/obj/libez80.rlib
make -C tests adl EZ80_LIB=obj/libez80.rlib
```

This executes linked ADL code, including startup, exit, redirection,
formatting, signed comparison and indirect calls. MOS, files, VDP output and joystick
ports are modeled. `tests/obj/fixture.trace` records each start.
The SDK, CPU library and emulator are external test dependencies.

For just the indirect-call checks, use `make -C tests indcall EZ80_LIB=obj/libez80.rlib`
after building the CPU library above. The model puts different valid C
targets in IY and HL and checks both helpers and an agondev `-O2` C
function-pointer call through IY. It verifies register state at callee
entry, three stack arguments, the HL result and both return paths.

### Unsigned byte division

`make -C tests bdivu` builds isolated consumers `rtdivz.bin` (`-Oz`) and
`rtdiv2.bin` (`-O2`). Check the maps for `libagon.a(bdivu.o)` and its
dependency `libagon.a(bdvrmu.o)`. The wrapper costs 10 bytes of code,
plus 15 if the division core is not already linked. Neither uses static data.

`make -C tests bdivu-adl EZ80_LIB=obj/libez80.rlib` also executes both
images in the CPU model (included in `adl`). It checks all 65,280 valid
byte pairs through the register ABI and the compiled C caller, including
register preservation and stack balance. The helper uses nine stack bytes
in addition to its three-byte return address. With register C set to zero the
v0.23 assembly returns `0xff` for all 256 dividends. This observation is
tested only at the assembly entry; division by zero in C is undefined.

### Keyboard map

`make -C tests kbmap` builds `tests/bin/rtkbmap.bin`. Check that
`_mos_getkbmap` comes from `libagon.a(mos_getkbmap.o)` in its link map.
`make -C tests kbmap-adl EZ80_LIB=obj/libez80.rlib` also executes the
linked wrapper and a C caller in the CPU model (included in `adl`).
The model supplies IX at `RST.LIL 08h`, A=1Eh. It checks the full HL
result, register and stack handling, and all 16 rows at three addresses.

On MOS 3, run `RUNBIN rtkbmap.bin` without changing the keyboard state
during the test. Expect `KBMAP xxxxxx OK` and a successful return to MOS.
The six hex digits should match `_keymap` in the running firmware's map.
The test compares two pointers and each live byte with `vdp_getKeyMap(i)`.
The comparison assumes stable keys; it does not inject key events.

### Direct FatFS output

`make -C tests fatfs` builds `tests/bin/rtfat.bin` as a separate consumer.
`make -C tests fatfs-adl EZ80_LIB=obj/libez80.rlib` also executes the
linked wrappers in the CPU model, substituting MOS replies at RST.LIL 08h.
This is included in `adl`. It covers full and partial 24-bit reads and
writes, EOF, errors, output guards, register arguments, stack and returns. It does not run
FatFS itself.

For a firmware check, use a disposable MOS 3 volume with no `/rt04.dat`.
Copy `rtfat.bin` to the root and run:

```text
RUNBIN rtfat.bin i
RUNBIN rtfat.bin
RUNBIN rtfat.bin
```

Expect `INVALID OK` (write and close on an unopened object), `FATFS OK`
(create, write, close, stat and reject a duplicate create), then `EXISTS`.
Verify `/rt04.dat` externally: 65,539 bytes, all zero except `A`, `B`, `C`,
`D` at offsets 0, 65535, 65536, 65538 respectively. The second create
must leave those bytes intact. The large buffer is test-only.

For a short write use a fresh FAT image with room for a directory entry
and only a few free data clusters (e.g. 8 KiB). Run `RUNBIN rtfat.bin s`
instead of the first ordinary write. Expect `SHORT OK`: `FR_OK`, a
nonzero count less than 65,539 and a matching file size after close.
Check the prefix on the host. A raw SD image exercises firmware FatFS;
a host filesystem adapter may implement different disk-full semantics.

### Direct FatFS readback and status

The same `rtfat.bin` also tests the SDK count-returning calls. Use separate
disposable FAT images with no `/rt06.dat`:

* `RUNBIN rtfat.bin r` expects `RW OK`. It writes 65,539 bytes, closes,
  reopens and checks the full block, a read past EOF, and a short read
  starting at offset 1. Zero-length calls must leave the position unchanged.
* `RUNBIN rtfat.bin q` expects `SHORT RW OK` with **exactly 8,192 free
  bytes** before the run. It checks the short write and reads back its
  entire prefix. Both modes use create-new. At offset `i`, the expected
  byte is `(i ^ (i >> 8) ^ (i >> 16)) & 255`.
* `RUNBIN rtfat.bin e` expects `CHAIN ERROR OK` on a deliberately
  inconsistent test image. On FAT16 with 2 KiB clusters, create a
  one-cluster `/broken.dat` and change only its directory size to
  4,096 bytes in the offline image. The first read must return 2,048
  bytes without EOF, with `FR_INT_ERR` still set after a second read.
  Discard this image after the test.
