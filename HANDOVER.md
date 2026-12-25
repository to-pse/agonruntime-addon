# Maintainer handover — agonruntime-addon 0.1.5

The [AGONZONE v0.2.0 runtime subset](README.md#provenance-and-terms) is
the historical base. Use the [current source tree](BUILD.md#application-integration)
for both games. Some members are selected only by other configurations
or consumers.
`runtime.mk` defines the package version, direct objects and formatter;
`sources.mk` orders the selected agondev members followed by the independent
IY call and FatFS write helpers. The [standalone build](BUILD.md)
uses the same rules as consumers. The archive contains 147 members
(formatter, 144 SDK members, two independent helpers); the four direct
objects are separate. Check the actual selection in each consumer map.

## Recent additions and evidence

- **0.1.5:** [unsigned byte division](BUILD.md#unsigned-byte-division).
  Preserve the distinct `__bdivu` entry and `__bdvrmu` core. The ADL CPU
  model checked all 65,280 valid operand pairs directly and through C at
  `-Oz` and `-O2`.
- **0.1.4:** [FatFS readback and status](BUILD.md#direct-fatfs-readback-and-status).
  The SDK read/write calls return counts. Check EOF, stored file error
  and close separately. MOS 3.0.2 in Fab exercised short transfers and
  an invalid cluster chain on disposable images.
- **0.1.3:** [keyboard map](BUILD.md#keyboard-map). MOS 3.0.2 in Fab
  confirmed the returned address. Read the live bitmap through a volatile
  pointer; do not assume an atomic sample across rows.

## Maintenance constraints

- Preserve the heap-free startup, shared callback limit, redirection cleanup,
  ADL `__setflag` flag/register contract and out-of-line `%lu` read.
  Keep the compiler's IY (`__indcall`) and HL (`__indcallhl`) targets distinct.
  Before retiring a workaround on a later SDK, compare linked callers and
  helpers and rerun the affected ADL cases.
- Direct FatFS uses caller-owned `FIL` objects. In `rt_ffs_write`, keep
  the MOS status in A and the 24-bit count in BC separate, even on failed
  writes. Run the [FatFS fixture](BUILD.md#direct-fatfs-output) on a disposable volume.
  On a firmware change, check `f_close` → `f_sync` and the MOS status return.
- [Regression fixture](BUILD.md#regression-fixture): keep host, modeled ADL
  and firmware results separate. Compare ordered archive member contents
  as well as file hashes; keep deterministic archive mode (`rcsD`). Verify
  link-map ownership and relinking in an isolated consumer copy.
- Later, a guarded MOS function-table lookup can live beside the independent
  helpers in `src/`, with an explicit archive entry. MOS 3.0+ is a platform
  requirement, not detected at runtime. Environment validation and
  configuration resolution belong to agonvec.
