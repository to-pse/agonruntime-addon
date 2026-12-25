# agonruntime-addon 0.1.5

A source-built runtime for single-threaded C games on **eZ80 ADL, MOS 3.0
or later**, using **agondev v0.23**. It replaces the SDK runtime at link
time with a selected subset, heap-free startup, static exit handling and
small independent helpers. It is not a full libc.

The historical starting point was `third_party/agondev-runtime-0.23/` from AGONZONE
`v0.2.0` (`dce0d2180623731f893aa14b6332c85d19eb8b20`). Games build their
own copy; there is no shared binary ABI or dependency on game code.
`AGONRUNTIME_ADDON_VERSION` in [runtime.mk](runtime.mk) defines the package
version independently of the SDK.

Use the [external source tree](BUILD.md#application-integration) and
[relink instructions](BUILD.md#relinking) for current builds.
Check the [supported interface](#supported-interface) before switching:
for example, `strtoul` is absent. Reassess local workarounds when a future
agondev release supplies a tested replacement.

## Changes to the runtime subset

| Version | Addition |
|---|---|
| 0.1.5 | [Unsigned byte division](BUILD.md#unsigned-byte-division): `__bdivu` calls the existing `__bdvrmu` core. |
| 0.1.4 | [FatFS readback and status](BUILD.md#direct-fatfs-readback-and-status): `ffs_fread`, `ffs_fwrite`, `ffs_feof`, `ffs_ferror` for direct score storage. |
| 0.1.3 | [Keyboard map](BUILD.md#keyboard-map): `mos_getkbmap` returns the live bitmap address. |
| 0.1.2 | [Direct FatFS output](BUILD.md#direct-fatfs-output): open, close and `rt_ffs_write` with independent status and count. |
| 0.1.1 | IY indirect-call helper `__indcall`, distinct from `__indcallhl`. |
| 0.1.0 | Standalone source subset with heap-free startup, static exit handling, integer formatting and independent signed comparison. |

## Provenance and terms

Base: [AgonPlatform/agondev v0.23](https://github.com/AgonPlatform/agondev/tree/43b66c104c5b99a3048a4905f6dd8c8e1f8d2af3),
commit `43b66c104c5b99a3048a4905f6dd8c8e1f8d2af3`. Original paths below
are relative to that commit. [sources.mk](sources.mk) lists the 144 selected
SDK translation units in archive order, followed by the independent IY
and FatFS write helpers (Linux AArch64, original SDK archive
SHA-256 `17baefd5acab60969b2b0407dae228c9ed24d42c4db9927609b02d1f05029e87`).
Only the selected sources are supplied. No SDK archive is required at link time.

| Files here | Origin and changes by Tobias Erichsen, 2026-12-21 unless noted | Terms |
|---|---|---|
| `src/lib/{libc,libclang,libcrt0,libmos,libvdp}/` | Same paths, unmodified, including `libc/console_input.h`. `lladd.src` supports the optional profiler. `libmos/ffs_{fopen,fclose,fread,fwrite,feof,ferror}.src`, `libmos/mos_getkbmap.src` and `libclang/bdivu.src` added from the same SDK revision on 2026-12-22. | LGPL v3 |
| `src/lib/libgpio/` | Same paths; changed only the include and added a change notice. | LGPL v3 |
| `include/` except files listed below | `release/include/` with the same relative paths. Includes Dean Belfield's `agon/mos.inc` and Paul Cawte's `stdio.inc`. | LGPL v3 |
| `include/errno.h` | `release/include/errno.h` reduced to `errno` and `EINVAL`; omitted unrelated manual excerpts. | LGPL v3 |
| `linker.conf` | `release/config/linker.conf`, unmodified. Heap bounds are address constants only. | LGPL v3 |
| `startup/crt0.src`, `startup/arg_processing.c` | `src/lib/libcrt0/`; removed heap setup and dynamic exit list, use bounded callbacks, check registration and clean up partial redirections. | LGPL v3; startup attribution below |
| `startup/static_exit.c`, `include/joystick-ports.inc`, `runtime.mk`, `sources.mk` | New static exit handling, four I/O addresses from [eZ80F92 PS0153](https://github.com/AgonPlatform/agondev/blob/89c07dd1e5ced72be0dee01e6bab451a9a5ed1a6/docs/ez80f92_datasheet.pdf) tables 7–8, and local build rules. | MIT |
| `src/setflag.asm` | Independent signed comparison helper from [AGONOIDS v0.2.1](https://github.com/to-pse/agonoids/blob/f522c6742967d1fc2c72f6b68aa1135d8471c6b7/src/setflag.asm), unmodified. | MIT |
| `src/indcall_iy.asm` | Independent ADL `__indcall` helper, 2026-12-22, based on the calling convention observed in agondev v0.23 compiler output. | MIT |
| `src/rt_ffs_write.src`, `include/rt_fatfs.h` | Independent ADL wrapper and declaration, 2026-12-22, using the MOS 3 FatFS write register contract (function 83h). | MIT |
| `src/textformat.c`, `include/textformat.h` | AGONZONE 0.1.74 `061044f`, based on AGONOIDS v0.2.1 `f522c674`; adapted the integer formatter to stdio names and return counts. Released here under MIT by the original author. | MIT |

The [maintainer's statement](https://github.com/AgonPlatform/agondev/issues/59#issuecomment-7671949799)
and the [AgDev](https://github.com/pcawte/AgDev) and
[CEdev](https://github.com/CE-Programming/toolchain) origins inform the
[LGPL v3](LICENSES/LGPL-3.0.txt) attribution. The v0.23 tag lacks a root
license. Preserve the individual notices. Paul Cawte adapted CE startup and
Dean Belfield's `init.asm` from the [Agon BBC BASIC ADL port](https://github.com/breakintoprogram/agon-bbc-basic-adl/tree/3901c2de520c3e9f96ad6f5f0ad9aaec3663e65f);
retain the [zlib notice](LICENSES/Zlib-agon-bbc-basic-adl.txt),
Copyright (c) 1984–2000 R.T. Russell, and mark alterations.

Local contributions Copyright (c) 2026 Tobias Erichsen. The [MIT terms](LICENSES/MIT.txt)
also apply separately to the new `close_redirect` helper, not to the
surrounding file. The MIT grant covers the independent additions listed
above. It does not relicense the inherited runtime or the modified LGPL
files. Keep both the [GPL](LICENSES/GPL-3.0.txt) and LGPL texts with them.
The `LICENSES/` directory contains the texts referenced by the source files.
Provided without warranty.

The standalone `Makefile` and local build rule adaptations are also MIT.
The external SDK tools are not bundled.

The [regression fixture](BUILD.md#regression-fixture) is MIT. Its Makefile,
`src/main.c`, `startup.py`, `trace.rs` and `ram.rs` under `tests/` adapt
the MIT startup fixture and CPU harness from AGONZONE v0.2.0 `tools/adl/`
(Copyright © 2026 Tobias Erichsen). The game-specific runs were removed;
the fixture now checks formatting, signed comparisons and basic I/O.
`tests/indcall.rs` and `tests/src/indcall.c` are new indirect-call tests;
`tests/bdivu.rs` and `tests/bdivu/main.c` check unsigned byte division;
`tests/fatfs.rs` and `tests/fatfs/main.c` check direct FatFS I/O;
`tests/kbmap.rs` and `tests/kbmap/main.c` check keyboard map access
(Copyright © 2026 Tobias Erichsen, MIT).
The external [ez80 CPU library](https://github.com/tomm/ez80/tree/v0.9.2)
is BSD-3-Clause; retain its notices if redistributing linked test tools.

### Distribution

Retain the copyright, attribution, license and warranty notices and all
four [license texts](LICENSES/). Mark modifications and dates. For a
statically linked application, check its link map and prominently identify
use of the modified LGPL v3 runtime. If the program displays copyright
notices, include the runtime notice and references to the GPL and LGPL there.
Allow modification and reverse engineering for debugging such changes.

Supply matching library and application sources, changes, build and
installation scripts, [relink instructions](BUILD.md#relinking) and any
required installation information. For downloads, provide equivalent access
to the exact Minimal Corresponding Source and Corresponding Application Code
alongside the binaries at no additional charge (LGPL §4d0, GPL §§5–6,
including §6d).

## Supported interface

* The ADL compiler helper `__bdivu` takes an unsigned byte dividend in B
  and a nonzero byte divisor in C. It returns the quotient in A, preserving
  BC, DE, HL, IX and IY. Flags are not preserved. This is a register ABI,
  not a C function declaration. See the [division fixture](BUILD.md#unsigned-byte-division).
* `uint8_t *mos_getkbmap(void)` in `<agon/mos.h>` returns the 24-bit
  address of the live 16-byte MOS keyboard bitmap. Retain the pointer as
  `const volatile uint8_t *` and read the required rows without modifying
  MOS memory. A set bit indicates a pressed key. Reads of multiple rows
  are not an atomic snapshot. See the [keyboard map fixture](BUILD.md#keyboard-map).
* In ADL mode, `__indcall` transfers control to the 24-bit address in IY;
  `__indcallhl` uses HL. Each leaves the registers, flags, arguments and
  stacked return address intact on entry to the callee. The callee returns
  directly to the compiler-generated caller.
* `atexit` and `on_exit` share 33 slots. Command-line redirection consumes
  one slot. Both return 0 on success and −1 for a null function or full
  table. Normal exit runs callbacks newest first; `_Exit` and `abort` bypass
  them. No heap. The MOS handle close used by stdio does not report media errors.
* For direct FatFS I/O in ADL with MB=0, include `<agon/mos.h>`.
  `ffs_fopen` and `ffs_fclose` return the FatFS status byte.
  Use a zero-initialized, caller-owned
  `FIL` and `FA_WRITE | FA_CREATE_NEW` to avoid replacing an existing file.
  `ffs_fread` and `ffs_fwrite` take a 24-bit byte count and return the
  actual count, **not** a status code. A zero-length request transfers
  zero bytes. Check `ffs_feof(file)` for end of file and `ffs_ferror(file)`
  for the error stored in the open `FIL`. This is not a last-call status:
  a short write can leave it at `FR_OK`. Always check the byte count.
  See the [FatFS fixture](BUILD.md#direct-fatfs-output).
* For a write with both results, include `<rt_fatfs.h>`.
  `rt_ffs_write(file, buffer, length, &actual)` returns the status byte
  and writes the full 24-bit count to independent, writable storage, even
  on error. Keep the buffer valid for the call. Require both `FR_OK` and
  `actual == length`; a full volume can produce a short successful write.
  Close after a successful open even if a write fails. Check the close
  result separately and preserve earlier errors. FatFS calls `f_sync` on
  close; this does not guarantee persistence through a power failure.
  `ffs_stat` can check the final byte size. Do not mix `FIL` objects with
  stdio streams or MOS handles.
* `printf` and `snprintf` use the declarations in `<stdio.h>`. This temporary
  replacement supports literal text, `%%`, `%c`, `%s` (decimal minimum width,
  optional `-` for left alignment), `%d`, `%ld`, `%u`, `%lu` (unsigned
  decimal fields allow space-padded minimum widths) and **only** `%02X`
  for an unsigned byte value. Hex always prints the low byte in two digits.
  Supply the correct promoted types. `read_ulong` must stay out of line:
  v0.23 `-O2` can otherwise read byte 3 from the next argument.
* On success the result is the character count excluding the final NUL,
  including characters truncated by `snprintf`. A nonzero size leaves a
  terminated buffer; `snprintf(NULL, 0, ...)` counts only. Console output
  goes through `putchar`, including redirection. A reported output error,
  unrecognized conversion or count beyond `INT_MAX` returns −1.
* Use only the listed templates. Unsupported flag/width combinations may be
  ignored or misformatted. No floats, precision, `*`, general hex, `ll`,
  positional arguments or other printf-family implementations. Declarations
  in SDK headers do not imply that the full SDK is linked. Host fixtures use
  `rt_printf`/`rt_snprintf` so their own libc remains independent.
