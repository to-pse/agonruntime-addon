# Maintainer handover

The baseline is the complete [AGONZONE v0.2.0 runtime subset](README.md),
including members selected only by other configurations or consumers.
`runtime.mk` defines the package version, direct objects and formatter;
`sources.mk` orders the selected agondev members followed by the independent
IY call helper. The [standalone build](BUILD.md)
uses the same rules as consumers.

- Preserve the heap-free startup, shared callback limit, redirection cleanup,
  ADL `__setflag` flag/register contract and out-of-line `%lu` read.
  Keep the compiler's IY (`__indcall`) and HL (`__indcallhl`) targets distinct.
  Before retiring a workaround on a later SDK, compare linked callers and
  helpers and rerun the affected ADL cases.
- [Regression fixture](BUILD.md#regression-fixture): keep host, modeled ADL
  and firmware results separate. Compare ordered archive member contents
  as well as file hashes; keep deterministic archive mode (`rcsD`). Verify
  link-map ownership and relinking in an isolated consumer copy.
- Later, a guarded MOS function-table lookup can live beside the independent
  helpers in `src/`, with an explicit archive entry. MOS 3.0+ is a platform
  requirement, not detected at runtime. Environment validation and
  configuration resolution belong to agonvec.
